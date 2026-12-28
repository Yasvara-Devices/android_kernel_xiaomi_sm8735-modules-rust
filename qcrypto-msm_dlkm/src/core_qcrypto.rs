// ===========================================================================
// LAYER 1: Module Core Logic — qcrypto
// Source: qcom/opensource/securemsm-kernel/crypto-qti/qcrypto.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

extern "C" {
    #[link_name = "__kabi_wrap_qcrypto_msm_dlkm_t0_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut _qcrypto_stat: crypto_stat = unsafe { core::mem::zeroed() };
    pub static mut _debug_dent: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static mut _debug_read_buf: [u8; 4096] = [0 as u8; 4096];
    pub static mut _qcrypto_init_assign: bool = false;
    pub static mut qcrypto_dev: crypto_priv = unsafe { core::mem::zeroed() };
    pub static mut _std_init_vector_sha1_uint8: [u8; 20] = unsafe { { let mut __init: [u8; 20] = core::mem::zeroed();
__init[0] = (((103 as i32)) as u8);
__init[1] = (((69 as i32)) as u8);
__init[2] = (((35 as i32)) as u8);
__init[3] = (((1 as i32)) as u8);
__init[4] = (((239 as i32)) as u8);
__init[5] = (((205 as i32)) as u8);
__init[6] = (((171 as i32)) as u8);
__init[7] = (((137 as i32)) as u8);
__init[8] = (((152 as i32)) as u8);
__init[9] = (((186 as i32)) as u8);
__init[10] = (((220 as i32)) as u8);
__init[11] = (((254 as i32)) as u8);
__init[12] = (((16 as i32)) as u8);
__init[13] = (((50 as i32)) as u8);
__init[14] = (((84 as i32)) as u8);
__init[15] = (((118 as i32)) as u8);
__init[16] = (((195 as i32)) as u8);
__init[17] = (((210 as i32)) as u8);
__init[18] = (((225 as i32)) as u8);
__init[19] = (((240 as i32)) as u8);
__init } };
    pub static mut _std_init_vector_sha256_uint8: [u8; 32] = unsafe { { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (((106 as i32)) as u8);
__init[1] = (((9 as i32)) as u8);
__init[2] = (((230 as i32)) as u8);
__init[3] = (((103 as i32)) as u8);
__init[4] = (((187 as i32)) as u8);
__init[5] = (((103 as i32)) as u8);
__init[6] = (((174 as i32)) as u8);
__init[7] = (((133 as i32)) as u8);
__init[8] = (((60 as i32)) as u8);
__init[9] = (((110 as i32)) as u8);
__init[10] = (((243 as i32)) as u8);
__init[11] = (((114 as i32)) as u8);
__init[12] = (((165 as i32)) as u8);
__init[13] = (((79 as i32)) as u8);
__init[14] = (((245 as i32)) as u8);
__init[15] = (((58 as i32)) as u8);
__init[16] = (((81 as i32)) as u8);
__init[17] = (((14 as i32)) as u8);
__init[18] = (((82 as i32)) as u8);
__init[19] = (((127 as i32)) as u8);
__init[20] = (((155 as i32)) as u8);
__init[21] = (((5 as i32)) as u8);
__init[22] = (((104 as i32)) as u8);
__init[23] = (((140 as i32)) as u8);
__init[24] = (((31 as i32)) as u8);
__init[25] = (((131 as i32)) as u8);
__init[26] = (((217 as i32)) as u8);
__init[27] = (((171 as i32)) as u8);
__init[28] = (((91 as i32)) as u8);
__init[29] = (((224 as i32)) as u8);
__init[30] = (((205 as i32)) as u8);
__init[31] = (((25 as i32)) as u8);
__init } };
    pub static mut _qcrypto_ahash_algos: [ahash_alg; 2] = unsafe { { let mut __init: [ahash_alg; 2] = core::mem::zeroed();
__init[0].init = Some(_sha1_init);
__init[0].update = Some(_sha1_update);
__init[0].r#final = Some(_sha1_final);
__init[0].digest = Some(_sha1_digest);
__init[0].export = Some(_sha1_export);
__init[0].import = Some(_sha1_import);
__init[0].halg.digestsize = (((20 as i32)) as u32);
__init[0].halg.statesize = (((96u64)) as u32);
__init[0].halg.base.cra_name[0] = 115u8;
__init[0].halg.base.cra_name[1] = 104u8;
__init[0].halg.base.cra_name[2] = 97u8;
__init[0].halg.base.cra_name[3] = 49u8;
__init[0].halg.base.cra_driver_name[0] = 113u8;
__init[0].halg.base.cra_driver_name[1] = 99u8;
__init[0].halg.base.cra_driver_name[2] = 114u8;
__init[0].halg.base.cra_driver_name[3] = 121u8;
__init[0].halg.base.cra_driver_name[4] = 112u8;
__init[0].halg.base.cra_driver_name[5] = 116u8;
__init[0].halg.base.cra_driver_name[6] = 111u8;
__init[0].halg.base.cra_driver_name[7] = 45u8;
__init[0].halg.base.cra_driver_name[8] = 115u8;
__init[0].halg.base.cra_driver_name[9] = 104u8;
__init[0].halg.base.cra_driver_name[10] = 97u8;
__init[0].halg.base.cra_driver_name[11] = 49u8;
__init[0].halg.base.cra_priority = (300 as i32);
__init[0].halg.base.cra_flags = (((128 as i32)) as u32);
__init[0].halg.base.cra_blocksize = (((64 as i32)) as u32);
__init[0].halg.base.cra_ctxsize = (((152u64)) as u32);
__init[0].halg.base.cra_alignmask = (0 as u32);
__init[0].halg.base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init[0].halg.base.cra_init = Some(_qcrypto_ahash_cra_init);
__init[0].halg.base.cra_exit = Some(_qcrypto_ahash_cra_exit);
__init[1].init = Some(_sha256_init);
__init[1].update = Some(_sha256_update);
__init[1].r#final = Some(_sha256_final);
__init[1].digest = Some(_sha256_digest);
__init[1].export = Some(_sha256_export);
__init[1].import = Some(_sha256_import);
__init[1].halg.digestsize = (((32 as i32)) as u32);
__init[1].halg.statesize = (((104u64)) as u32);
__init[1].halg.base.cra_name[0] = 115u8;
__init[1].halg.base.cra_name[1] = 104u8;
__init[1].halg.base.cra_name[2] = 97u8;
__init[1].halg.base.cra_name[3] = 50u8;
__init[1].halg.base.cra_name[4] = 53u8;
__init[1].halg.base.cra_name[5] = 54u8;
__init[1].halg.base.cra_driver_name[0] = 113u8;
__init[1].halg.base.cra_driver_name[1] = 99u8;
__init[1].halg.base.cra_driver_name[2] = 114u8;
__init[1].halg.base.cra_driver_name[3] = 121u8;
__init[1].halg.base.cra_driver_name[4] = 112u8;
__init[1].halg.base.cra_driver_name[5] = 116u8;
__init[1].halg.base.cra_driver_name[6] = 111u8;
__init[1].halg.base.cra_driver_name[7] = 45u8;
__init[1].halg.base.cra_driver_name[8] = 115u8;
__init[1].halg.base.cra_driver_name[9] = 104u8;
__init[1].halg.base.cra_driver_name[10] = 97u8;
__init[1].halg.base.cra_driver_name[11] = 50u8;
__init[1].halg.base.cra_driver_name[12] = 53u8;
__init[1].halg.base.cra_driver_name[13] = 54u8;
__init[1].halg.base.cra_priority = (300 as i32);
__init[1].halg.base.cra_flags = (((128 as i32)) as u32);
__init[1].halg.base.cra_blocksize = (((64 as i32)) as u32);
__init[1].halg.base.cra_ctxsize = (((152u64)) as u32);
__init[1].halg.base.cra_alignmask = (0 as u32);
__init[1].halg.base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init[1].halg.base.cra_init = Some(_qcrypto_ahash_cra_init);
__init[1].halg.base.cra_exit = Some(_qcrypto_ahash_cra_exit);
__init } };
    pub static mut _qcrypto_sha_hmac_algos: [ahash_alg; 2] = unsafe { { let mut __init: [ahash_alg; 2] = core::mem::zeroed();
__init[0].init = Some(_sha1_hmac_init);
__init[0].update = Some(_sha1_hmac_update);
__init[0].r#final = Some(_sha1_hmac_final);
__init[0].export = Some(_sha1_hmac_export);
__init[0].import = Some(_sha1_hmac_import);
__init[0].digest = Some(_sha1_hmac_digest);
__init[0].setkey = Some(_sha1_hmac_setkey);
__init[0].halg.digestsize = (((20 as i32)) as u32);
__init[0].halg.statesize = (((96u64)) as u32);
__init[0].halg.base.cra_name[0] = 104u8;
__init[0].halg.base.cra_name[1] = 109u8;
__init[0].halg.base.cra_name[2] = 97u8;
__init[0].halg.base.cra_name[3] = 99u8;
__init[0].halg.base.cra_name[4] = 40u8;
__init[0].halg.base.cra_name[5] = 115u8;
__init[0].halg.base.cra_name[6] = 104u8;
__init[0].halg.base.cra_name[7] = 97u8;
__init[0].halg.base.cra_name[8] = 49u8;
__init[0].halg.base.cra_name[9] = 41u8;
__init[0].halg.base.cra_driver_name[0] = 113u8;
__init[0].halg.base.cra_driver_name[1] = 99u8;
__init[0].halg.base.cra_driver_name[2] = 114u8;
__init[0].halg.base.cra_driver_name[3] = 121u8;
__init[0].halg.base.cra_driver_name[4] = 112u8;
__init[0].halg.base.cra_driver_name[5] = 116u8;
__init[0].halg.base.cra_driver_name[6] = 111u8;
__init[0].halg.base.cra_driver_name[7] = 45u8;
__init[0].halg.base.cra_driver_name[8] = 104u8;
__init[0].halg.base.cra_driver_name[9] = 109u8;
__init[0].halg.base.cra_driver_name[10] = 97u8;
__init[0].halg.base.cra_driver_name[11] = 99u8;
__init[0].halg.base.cra_driver_name[12] = 45u8;
__init[0].halg.base.cra_driver_name[13] = 115u8;
__init[0].halg.base.cra_driver_name[14] = 104u8;
__init[0].halg.base.cra_driver_name[15] = 97u8;
__init[0].halg.base.cra_driver_name[16] = 49u8;
__init[0].halg.base.cra_priority = (300 as i32);
__init[0].halg.base.cra_flags = (((128 as i32)) as u32);
__init[0].halg.base.cra_blocksize = (((64 as i32)) as u32);
__init[0].halg.base.cra_ctxsize = (((152u64)) as u32);
__init[0].halg.base.cra_alignmask = (0 as u32);
__init[0].halg.base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init[0].halg.base.cra_init = Some(_qcrypto_ahash_hmac_cra_init);
__init[0].halg.base.cra_exit = Some(_qcrypto_ahash_cra_exit);
__init[1].init = Some(_sha256_hmac_init);
__init[1].update = Some(_sha256_hmac_update);
__init[1].r#final = Some(_sha256_hmac_final);
__init[1].export = Some(_sha256_hmac_export);
__init[1].import = Some(_sha256_hmac_import);
__init[1].digest = Some(_sha256_hmac_digest);
__init[1].setkey = Some(_sha256_hmac_setkey);
__init[1].halg.digestsize = (((32 as i32)) as u32);
__init[1].halg.statesize = (((104u64)) as u32);
__init[1].halg.base.cra_name[0] = 104u8;
__init[1].halg.base.cra_name[1] = 109u8;
__init[1].halg.base.cra_name[2] = 97u8;
__init[1].halg.base.cra_name[3] = 99u8;
__init[1].halg.base.cra_name[4] = 40u8;
__init[1].halg.base.cra_name[5] = 115u8;
__init[1].halg.base.cra_name[6] = 104u8;
__init[1].halg.base.cra_name[7] = 97u8;
__init[1].halg.base.cra_name[8] = 50u8;
__init[1].halg.base.cra_name[9] = 53u8;
__init[1].halg.base.cra_name[10] = 54u8;
__init[1].halg.base.cra_name[11] = 41u8;
__init[1].halg.base.cra_driver_name[0] = 113u8;
__init[1].halg.base.cra_driver_name[1] = 99u8;
__init[1].halg.base.cra_driver_name[2] = 114u8;
__init[1].halg.base.cra_driver_name[3] = 121u8;
__init[1].halg.base.cra_driver_name[4] = 112u8;
__init[1].halg.base.cra_driver_name[5] = 116u8;
__init[1].halg.base.cra_driver_name[6] = 111u8;
__init[1].halg.base.cra_driver_name[7] = 45u8;
__init[1].halg.base.cra_driver_name[8] = 104u8;
__init[1].halg.base.cra_driver_name[9] = 109u8;
__init[1].halg.base.cra_driver_name[10] = 97u8;
__init[1].halg.base.cra_driver_name[11] = 99u8;
__init[1].halg.base.cra_driver_name[12] = 45u8;
__init[1].halg.base.cra_driver_name[13] = 115u8;
__init[1].halg.base.cra_driver_name[14] = 104u8;
__init[1].halg.base.cra_driver_name[15] = 97u8;
__init[1].halg.base.cra_driver_name[16] = 50u8;
__init[1].halg.base.cra_driver_name[17] = 53u8;
__init[1].halg.base.cra_driver_name[18] = 54u8;
__init[1].halg.base.cra_priority = (300 as i32);
__init[1].halg.base.cra_flags = (((128 as i32)) as u32);
__init[1].halg.base.cra_blocksize = (((64 as i32)) as u32);
__init[1].halg.base.cra_ctxsize = (((152u64)) as u32);
__init[1].halg.base.cra_alignmask = (0 as u32);
__init[1].halg.base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init[1].halg.base.cra_init = Some(_qcrypto_ahash_hmac_cra_init);
__init[1].halg.base.cra_exit = Some(_qcrypto_ahash_cra_exit);
__init } };
    pub static mut _qcrypto_sk_cipher_algos: [skcipher_alg; 7] = unsafe { { let mut __init: [skcipher_alg; 7] = core::mem::zeroed();
__init[0].setkey = Some(_qcrypto_setkey_aes);
__init[0].encrypt = Some(_qcrypto_enc_aes_ecb);
__init[0].decrypt = Some(_qcrypto_dec_aes_ecb);
__init[0].init = Some(_qcrypto_aes_skcipher_init);
__init[0].exit = Some(_qcrypto_aes_skcipher_exit);
__init[0].min_keysize = (((16 as i32)) as u32);
__init[0].max_keysize = (((32 as i32)) as u32);
__init[0].base.cra_name[0] = 101u8;
__init[0].base.cra_name[1] = 99u8;
__init[0].base.cra_name[2] = 98u8;
__init[0].base.cra_name[3] = 40u8;
__init[0].base.cra_name[4] = 97u8;
__init[0].base.cra_name[5] = 101u8;
__init[0].base.cra_name[6] = 115u8;
__init[0].base.cra_name[7] = 41u8;
__init[0].base.cra_driver_name[0] = 113u8;
__init[0].base.cra_driver_name[1] = 99u8;
__init[0].base.cra_driver_name[2] = 114u8;
__init[0].base.cra_driver_name[3] = 121u8;
__init[0].base.cra_driver_name[4] = 112u8;
__init[0].base.cra_driver_name[5] = 116u8;
__init[0].base.cra_driver_name[6] = 111u8;
__init[0].base.cra_driver_name[7] = 45u8;
__init[0].base.cra_driver_name[8] = 101u8;
__init[0].base.cra_driver_name[9] = 99u8;
__init[0].base.cra_driver_name[10] = 98u8;
__init[0].base.cra_driver_name[11] = 45u8;
__init[0].base.cra_driver_name[12] = 97u8;
__init[0].base.cra_driver_name[13] = 101u8;
__init[0].base.cra_driver_name[14] = 115u8;
__init[0].base.cra_priority = (300 as i32);
__init[0].base.cra_flags = (((384 as i32)) as u32);
__init[0].base.cra_blocksize = (((16 as i32)) as u32);
__init[0].base.cra_ctxsize = (((216u64)) as u32);
__init[0].base.cra_alignmask = (0 as u32);
__init[0].base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init[1].setkey = Some(_qcrypto_setkey_aes);
__init[1].encrypt = Some(_qcrypto_enc_aes_cbc);
__init[1].decrypt = Some(_qcrypto_dec_aes_cbc);
__init[1].init = Some(_qcrypto_aes_skcipher_init);
__init[1].exit = Some(_qcrypto_aes_skcipher_exit);
__init[1].min_keysize = (((16 as i32)) as u32);
__init[1].max_keysize = (((32 as i32)) as u32);
__init[1].ivsize = (((16 as i32)) as u32);
__init[1].base.cra_name[0] = 99u8;
__init[1].base.cra_name[1] = 98u8;
__init[1].base.cra_name[2] = 99u8;
__init[1].base.cra_name[3] = 40u8;
__init[1].base.cra_name[4] = 97u8;
__init[1].base.cra_name[5] = 101u8;
__init[1].base.cra_name[6] = 115u8;
__init[1].base.cra_name[7] = 41u8;
__init[1].base.cra_driver_name[0] = 113u8;
__init[1].base.cra_driver_name[1] = 99u8;
__init[1].base.cra_driver_name[2] = 114u8;
__init[1].base.cra_driver_name[3] = 121u8;
__init[1].base.cra_driver_name[4] = 112u8;
__init[1].base.cra_driver_name[5] = 116u8;
__init[1].base.cra_driver_name[6] = 111u8;
__init[1].base.cra_driver_name[7] = 45u8;
__init[1].base.cra_driver_name[8] = 99u8;
__init[1].base.cra_driver_name[9] = 98u8;
__init[1].base.cra_driver_name[10] = 99u8;
__init[1].base.cra_driver_name[11] = 45u8;
__init[1].base.cra_driver_name[12] = 97u8;
__init[1].base.cra_driver_name[13] = 101u8;
__init[1].base.cra_driver_name[14] = 115u8;
__init[1].base.cra_priority = (300 as i32);
__init[1].base.cra_flags = (((384 as i32)) as u32);
__init[1].base.cra_blocksize = (((16 as i32)) as u32);
__init[1].base.cra_ctxsize = (((216u64)) as u32);
__init[1].base.cra_alignmask = (0 as u32);
__init[1].base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init[2].setkey = Some(_qcrypto_setkey_aes);
__init[2].encrypt = Some(_qcrypto_enc_aes_ctr);
__init[2].decrypt = Some(_qcrypto_dec_aes_ctr);
__init[2].init = Some(_qcrypto_aes_skcipher_init);
__init[2].exit = Some(_qcrypto_aes_skcipher_exit);
__init[2].min_keysize = (((16 as i32)) as u32);
__init[2].max_keysize = (((32 as i32)) as u32);
__init[2].ivsize = (((16 as i32)) as u32);
__init[2].base.cra_name[0] = 99u8;
__init[2].base.cra_name[1] = 116u8;
__init[2].base.cra_name[2] = 114u8;
__init[2].base.cra_name[3] = 40u8;
__init[2].base.cra_name[4] = 97u8;
__init[2].base.cra_name[5] = 101u8;
__init[2].base.cra_name[6] = 115u8;
__init[2].base.cra_name[7] = 41u8;
__init[2].base.cra_driver_name[0] = 113u8;
__init[2].base.cra_driver_name[1] = 99u8;
__init[2].base.cra_driver_name[2] = 114u8;
__init[2].base.cra_driver_name[3] = 121u8;
__init[2].base.cra_driver_name[4] = 112u8;
__init[2].base.cra_driver_name[5] = 116u8;
__init[2].base.cra_driver_name[6] = 111u8;
__init[2].base.cra_driver_name[7] = 45u8;
__init[2].base.cra_driver_name[8] = 99u8;
__init[2].base.cra_driver_name[9] = 116u8;
__init[2].base.cra_driver_name[10] = 114u8;
__init[2].base.cra_driver_name[11] = 45u8;
__init[2].base.cra_driver_name[12] = 97u8;
__init[2].base.cra_driver_name[13] = 101u8;
__init[2].base.cra_driver_name[14] = 115u8;
__init[2].base.cra_priority = (300 as i32);
__init[2].base.cra_flags = (((384 as i32)) as u32);
__init[2].base.cra_blocksize = (((16 as i32)) as u32);
__init[2].base.cra_ctxsize = (((216u64)) as u32);
__init[2].base.cra_alignmask = (0 as u32);
__init[2].base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init[3].setkey = Some(_qcrypto_setkey_des);
__init[3].encrypt = Some(_qcrypto_enc_des_ecb);
__init[3].decrypt = Some(_qcrypto_dec_des_ecb);
__init[3].init = Some(_qcrypto_skcipher_init);
__init[3].exit = Some(_qcrypto_skcipher_exit);
__init[3].min_keysize = (((8 as i32)) as u32);
__init[3].max_keysize = (((8 as i32)) as u32);
__init[3].base.cra_name[0] = 101u8;
__init[3].base.cra_name[1] = 99u8;
__init[3].base.cra_name[2] = 98u8;
__init[3].base.cra_name[3] = 40u8;
__init[3].base.cra_name[4] = 100u8;
__init[3].base.cra_name[5] = 101u8;
__init[3].base.cra_name[6] = 115u8;
__init[3].base.cra_name[7] = 41u8;
__init[3].base.cra_driver_name[0] = 113u8;
__init[3].base.cra_driver_name[1] = 99u8;
__init[3].base.cra_driver_name[2] = 114u8;
__init[3].base.cra_driver_name[3] = 121u8;
__init[3].base.cra_driver_name[4] = 112u8;
__init[3].base.cra_driver_name[5] = 116u8;
__init[3].base.cra_driver_name[6] = 111u8;
__init[3].base.cra_driver_name[7] = 45u8;
__init[3].base.cra_driver_name[8] = 101u8;
__init[3].base.cra_driver_name[9] = 99u8;
__init[3].base.cra_driver_name[10] = 98u8;
__init[3].base.cra_driver_name[11] = 45u8;
__init[3].base.cra_driver_name[12] = 100u8;
__init[3].base.cra_driver_name[13] = 101u8;
__init[3].base.cra_driver_name[14] = 115u8;
__init[3].base.cra_priority = (300 as i32);
__init[3].base.cra_flags = (((128 as i32)) as u32);
__init[3].base.cra_blocksize = (((8 as i32)) as u32);
__init[3].base.cra_ctxsize = (((216u64)) as u32);
__init[3].base.cra_alignmask = (0 as u32);
__init[3].base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init[4].setkey = Some(_qcrypto_setkey_des);
__init[4].encrypt = Some(_qcrypto_enc_des_cbc);
__init[4].decrypt = Some(_qcrypto_dec_des_cbc);
__init[4].init = Some(_qcrypto_skcipher_init);
__init[4].exit = Some(_qcrypto_skcipher_exit);
__init[4].min_keysize = (((8 as i32)) as u32);
__init[4].max_keysize = (((8 as i32)) as u32);
__init[4].ivsize = (((8 as i32)) as u32);
__init[4].base.cra_name[0] = 99u8;
__init[4].base.cra_name[1] = 98u8;
__init[4].base.cra_name[2] = 99u8;
__init[4].base.cra_name[3] = 40u8;
__init[4].base.cra_name[4] = 100u8;
__init[4].base.cra_name[5] = 101u8;
__init[4].base.cra_name[6] = 115u8;
__init[4].base.cra_name[7] = 41u8;
__init[4].base.cra_driver_name[0] = 113u8;
__init[4].base.cra_driver_name[1] = 99u8;
__init[4].base.cra_driver_name[2] = 114u8;
__init[4].base.cra_driver_name[3] = 121u8;
__init[4].base.cra_driver_name[4] = 112u8;
__init[4].base.cra_driver_name[5] = 116u8;
__init[4].base.cra_driver_name[6] = 111u8;
__init[4].base.cra_driver_name[7] = 45u8;
__init[4].base.cra_driver_name[8] = 99u8;
__init[4].base.cra_driver_name[9] = 98u8;
__init[4].base.cra_driver_name[10] = 99u8;
__init[4].base.cra_driver_name[11] = 45u8;
__init[4].base.cra_driver_name[12] = 100u8;
__init[4].base.cra_driver_name[13] = 101u8;
__init[4].base.cra_driver_name[14] = 115u8;
__init[4].base.cra_priority = (300 as i32);
__init[4].base.cra_flags = (((128 as i32)) as u32);
__init[4].base.cra_blocksize = (((8 as i32)) as u32);
__init[4].base.cra_ctxsize = (((216u64)) as u32);
__init[4].base.cra_alignmask = (0 as u32);
__init[4].base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init[5].setkey = Some(_qcrypto_setkey_3des);
__init[5].encrypt = Some(_qcrypto_enc_3des_ecb);
__init[5].decrypt = Some(_qcrypto_dec_3des_ecb);
__init[5].init = Some(_qcrypto_skcipher_init);
__init[5].exit = Some(_qcrypto_skcipher_exit);
__init[5].min_keysize = (((24 as i32)) as u32);
__init[5].max_keysize = (((24 as i32)) as u32);
__init[5].base.cra_name[0] = 101u8;
__init[5].base.cra_name[1] = 99u8;
__init[5].base.cra_name[2] = 98u8;
__init[5].base.cra_name[3] = 40u8;
__init[5].base.cra_name[4] = 100u8;
__init[5].base.cra_name[5] = 101u8;
__init[5].base.cra_name[6] = 115u8;
__init[5].base.cra_name[7] = 51u8;
__init[5].base.cra_name[8] = 95u8;
__init[5].base.cra_name[9] = 101u8;
__init[5].base.cra_name[10] = 100u8;
__init[5].base.cra_name[11] = 101u8;
__init[5].base.cra_name[12] = 41u8;
__init[5].base.cra_driver_name[0] = 113u8;
__init[5].base.cra_driver_name[1] = 99u8;
__init[5].base.cra_driver_name[2] = 114u8;
__init[5].base.cra_driver_name[3] = 121u8;
__init[5].base.cra_driver_name[4] = 112u8;
__init[5].base.cra_driver_name[5] = 116u8;
__init[5].base.cra_driver_name[6] = 111u8;
__init[5].base.cra_driver_name[7] = 45u8;
__init[5].base.cra_driver_name[8] = 101u8;
__init[5].base.cra_driver_name[9] = 99u8;
__init[5].base.cra_driver_name[10] = 98u8;
__init[5].base.cra_driver_name[11] = 45u8;
__init[5].base.cra_driver_name[12] = 51u8;
__init[5].base.cra_driver_name[13] = 100u8;
__init[5].base.cra_driver_name[14] = 101u8;
__init[5].base.cra_driver_name[15] = 115u8;
__init[5].base.cra_priority = (300 as i32);
__init[5].base.cra_flags = (((128 as i32)) as u32);
__init[5].base.cra_blocksize = (((8 as i32)) as u32);
__init[5].base.cra_ctxsize = (((216u64)) as u32);
__init[5].base.cra_alignmask = (0 as u32);
__init[5].base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init[6].setkey = Some(_qcrypto_setkey_3des);
__init[6].encrypt = Some(_qcrypto_enc_3des_cbc);
__init[6].decrypt = Some(_qcrypto_dec_3des_cbc);
__init[6].init = Some(_qcrypto_skcipher_init);
__init[6].exit = Some(_qcrypto_skcipher_exit);
__init[6].min_keysize = (((24 as i32)) as u32);
__init[6].max_keysize = (((24 as i32)) as u32);
__init[6].ivsize = (((8 as i32)) as u32);
__init[6].base.cra_name[0] = 99u8;
__init[6].base.cra_name[1] = 98u8;
__init[6].base.cra_name[2] = 99u8;
__init[6].base.cra_name[3] = 40u8;
__init[6].base.cra_name[4] = 100u8;
__init[6].base.cra_name[5] = 101u8;
__init[6].base.cra_name[6] = 115u8;
__init[6].base.cra_name[7] = 51u8;
__init[6].base.cra_name[8] = 95u8;
__init[6].base.cra_name[9] = 101u8;
__init[6].base.cra_name[10] = 100u8;
__init[6].base.cra_name[11] = 101u8;
__init[6].base.cra_name[12] = 41u8;
__init[6].base.cra_driver_name[0] = 113u8;
__init[6].base.cra_driver_name[1] = 99u8;
__init[6].base.cra_driver_name[2] = 114u8;
__init[6].base.cra_driver_name[3] = 121u8;
__init[6].base.cra_driver_name[4] = 112u8;
__init[6].base.cra_driver_name[5] = 116u8;
__init[6].base.cra_driver_name[6] = 111u8;
__init[6].base.cra_driver_name[7] = 45u8;
__init[6].base.cra_driver_name[8] = 99u8;
__init[6].base.cra_driver_name[9] = 98u8;
__init[6].base.cra_driver_name[10] = 99u8;
__init[6].base.cra_driver_name[11] = 45u8;
__init[6].base.cra_driver_name[12] = 51u8;
__init[6].base.cra_driver_name[13] = 100u8;
__init[6].base.cra_driver_name[14] = 101u8;
__init[6].base.cra_driver_name[15] = 115u8;
__init[6].base.cra_priority = (300 as i32);
__init[6].base.cra_flags = (((128 as i32)) as u32);
__init[6].base.cra_blocksize = (((8 as i32)) as u32);
__init[6].base.cra_ctxsize = (((216u64)) as u32);
__init[6].base.cra_alignmask = (0 as u32);
__init[6].base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init } };
    pub static mut _qcrypto_sk_cipher_xts_algo: skcipher_alg = unsafe { { let mut __init: skcipher_alg = core::mem::zeroed();
__init.setkey = Some(_qcrypto_setkey_aes_xts);
__init.encrypt = Some(_qcrypto_enc_aes_xts);
__init.decrypt = Some(_qcrypto_dec_aes_xts);
__init.init = Some(_qcrypto_skcipher_init);
__init.exit = Some(_qcrypto_skcipher_exit);
__init.min_keysize = (((16 as i32)) as u32);
__init.max_keysize = (((32 as i32)) as u32);
__init.ivsize = (((16 as i32)) as u32);
__init.base.cra_name[0] = 120u8;
__init.base.cra_name[1] = 116u8;
__init.base.cra_name[2] = 115u8;
__init.base.cra_name[3] = 40u8;
__init.base.cra_name[4] = 97u8;
__init.base.cra_name[5] = 101u8;
__init.base.cra_name[6] = 115u8;
__init.base.cra_name[7] = 41u8;
__init.base.cra_driver_name[0] = 113u8;
__init.base.cra_driver_name[1] = 99u8;
__init.base.cra_driver_name[2] = 114u8;
__init.base.cra_driver_name[3] = 121u8;
__init.base.cra_driver_name[4] = 112u8;
__init.base.cra_driver_name[5] = 116u8;
__init.base.cra_driver_name[6] = 111u8;
__init.base.cra_driver_name[7] = 45u8;
__init.base.cra_driver_name[8] = 120u8;
__init.base.cra_driver_name[9] = 116u8;
__init.base.cra_driver_name[10] = 115u8;
__init.base.cra_driver_name[11] = 45u8;
__init.base.cra_driver_name[12] = 97u8;
__init.base.cra_driver_name[13] = 101u8;
__init.base.cra_driver_name[14] = 115u8;
__init.base.cra_priority = (300 as i32);
__init.base.cra_flags = (((128 as i32)) as u32);
__init.base.cra_blocksize = (((16 as i32)) as u32);
__init.base.cra_ctxsize = (((216u64)) as u32);
__init.base.cra_alignmask = (0 as u32);
__init.base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init } };
    pub static mut _qcrypto_aead_sha1_hmac_algos: [aead_alg; 3] = unsafe { { let mut __init: [aead_alg; 3] = core::mem::zeroed();
__init[0].setkey = Some(_qcrypto_aead_setkey);
__init[0].setauthsize = Some(_qcrypto_aead_setauthsize);
__init[0].encrypt = Some(_qcrypto_aead_encrypt_aes_cbc);
__init[0].decrypt = Some(_qcrypto_aead_decrypt_aes_cbc);
__init[0].init = Some(_qcrypto_cra_aead_aes_sha1_init);
__init[0].exit = Some(_qcrypto_cra_aead_aes_exit);
__init[0].ivsize = (((16 as i32)) as u32);
__init[0].maxauthsize = (((20 as i32)) as u32);
__init[0].base.cra_name[0] = 97u8;
__init[0].base.cra_name[1] = 117u8;
__init[0].base.cra_name[2] = 116u8;
__init[0].base.cra_name[3] = 104u8;
__init[0].base.cra_name[4] = 101u8;
__init[0].base.cra_name[5] = 110u8;
__init[0].base.cra_name[6] = 99u8;
__init[0].base.cra_name[7] = 40u8;
__init[0].base.cra_name[8] = 104u8;
__init[0].base.cra_name[9] = 109u8;
__init[0].base.cra_name[10] = 97u8;
__init[0].base.cra_name[11] = 99u8;
__init[0].base.cra_name[12] = 40u8;
__init[0].base.cra_name[13] = 115u8;
__init[0].base.cra_name[14] = 104u8;
__init[0].base.cra_name[15] = 97u8;
__init[0].base.cra_name[16] = 49u8;
__init[0].base.cra_name[17] = 41u8;
__init[0].base.cra_name[18] = 44u8;
__init[0].base.cra_name[19] = 99u8;
__init[0].base.cra_name[20] = 98u8;
__init[0].base.cra_name[21] = 99u8;
__init[0].base.cra_name[22] = 40u8;
__init[0].base.cra_name[23] = 97u8;
__init[0].base.cra_name[24] = 101u8;
__init[0].base.cra_name[25] = 115u8;
__init[0].base.cra_name[26] = 41u8;
__init[0].base.cra_name[27] = 41u8;
__init[0].base.cra_driver_name[0] = 113u8;
__init[0].base.cra_driver_name[1] = 99u8;
__init[0].base.cra_driver_name[2] = 114u8;
__init[0].base.cra_driver_name[3] = 121u8;
__init[0].base.cra_driver_name[4] = 112u8;
__init[0].base.cra_driver_name[5] = 116u8;
__init[0].base.cra_driver_name[6] = 111u8;
__init[0].base.cra_driver_name[7] = 45u8;
__init[0].base.cra_driver_name[8] = 97u8;
__init[0].base.cra_driver_name[9] = 101u8;
__init[0].base.cra_driver_name[10] = 97u8;
__init[0].base.cra_driver_name[11] = 100u8;
__init[0].base.cra_driver_name[12] = 45u8;
__init[0].base.cra_driver_name[13] = 104u8;
__init[0].base.cra_driver_name[14] = 109u8;
__init[0].base.cra_driver_name[15] = 97u8;
__init[0].base.cra_driver_name[16] = 99u8;
__init[0].base.cra_driver_name[17] = 45u8;
__init[0].base.cra_driver_name[18] = 115u8;
__init[0].base.cra_driver_name[19] = 104u8;
__init[0].base.cra_driver_name[20] = 97u8;
__init[0].base.cra_driver_name[21] = 49u8;
__init[0].base.cra_driver_name[22] = 45u8;
__init[0].base.cra_driver_name[23] = 99u8;
__init[0].base.cra_driver_name[24] = 98u8;
__init[0].base.cra_driver_name[25] = 99u8;
__init[0].base.cra_driver_name[26] = 45u8;
__init[0].base.cra_driver_name[27] = 97u8;
__init[0].base.cra_driver_name[28] = 101u8;
__init[0].base.cra_driver_name[29] = 115u8;
__init[0].base.cra_priority = (300 as i32);
__init[0].base.cra_flags = (((128 as i32)) as u32);
__init[0].base.cra_blocksize = (((16 as i32)) as u32);
__init[0].base.cra_ctxsize = (((216u64)) as u32);
__init[0].base.cra_alignmask = (0 as u32);
__init[0].base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init[1].setkey = Some(_qcrypto_aead_setkey);
__init[1].setauthsize = Some(_qcrypto_aead_setauthsize);
__init[1].encrypt = Some(_qcrypto_aead_encrypt_des_cbc);
__init[1].decrypt = Some(_qcrypto_aead_decrypt_des_cbc);
__init[1].init = Some(_qcrypto_cra_aead_sha1_init);
__init[1].exit = Some(_qcrypto_cra_aead_exit);
__init[1].ivsize = (((8 as i32)) as u32);
__init[1].maxauthsize = (((20 as i32)) as u32);
__init[1].base.cra_name[0] = 97u8;
__init[1].base.cra_name[1] = 117u8;
__init[1].base.cra_name[2] = 116u8;
__init[1].base.cra_name[3] = 104u8;
__init[1].base.cra_name[4] = 101u8;
__init[1].base.cra_name[5] = 110u8;
__init[1].base.cra_name[6] = 99u8;
__init[1].base.cra_name[7] = 40u8;
__init[1].base.cra_name[8] = 104u8;
__init[1].base.cra_name[9] = 109u8;
__init[1].base.cra_name[10] = 97u8;
__init[1].base.cra_name[11] = 99u8;
__init[1].base.cra_name[12] = 40u8;
__init[1].base.cra_name[13] = 115u8;
__init[1].base.cra_name[14] = 104u8;
__init[1].base.cra_name[15] = 97u8;
__init[1].base.cra_name[16] = 49u8;
__init[1].base.cra_name[17] = 41u8;
__init[1].base.cra_name[18] = 44u8;
__init[1].base.cra_name[19] = 99u8;
__init[1].base.cra_name[20] = 98u8;
__init[1].base.cra_name[21] = 99u8;
__init[1].base.cra_name[22] = 40u8;
__init[1].base.cra_name[23] = 100u8;
__init[1].base.cra_name[24] = 101u8;
__init[1].base.cra_name[25] = 115u8;
__init[1].base.cra_name[26] = 41u8;
__init[1].base.cra_name[27] = 41u8;
__init[1].base.cra_driver_name[0] = 113u8;
__init[1].base.cra_driver_name[1] = 99u8;
__init[1].base.cra_driver_name[2] = 114u8;
__init[1].base.cra_driver_name[3] = 121u8;
__init[1].base.cra_driver_name[4] = 112u8;
__init[1].base.cra_driver_name[5] = 116u8;
__init[1].base.cra_driver_name[6] = 111u8;
__init[1].base.cra_driver_name[7] = 45u8;
__init[1].base.cra_driver_name[8] = 97u8;
__init[1].base.cra_driver_name[9] = 101u8;
__init[1].base.cra_driver_name[10] = 97u8;
__init[1].base.cra_driver_name[11] = 100u8;
__init[1].base.cra_driver_name[12] = 45u8;
__init[1].base.cra_driver_name[13] = 104u8;
__init[1].base.cra_driver_name[14] = 109u8;
__init[1].base.cra_driver_name[15] = 97u8;
__init[1].base.cra_driver_name[16] = 99u8;
__init[1].base.cra_driver_name[17] = 45u8;
__init[1].base.cra_driver_name[18] = 115u8;
__init[1].base.cra_driver_name[19] = 104u8;
__init[1].base.cra_driver_name[20] = 97u8;
__init[1].base.cra_driver_name[21] = 49u8;
__init[1].base.cra_driver_name[22] = 45u8;
__init[1].base.cra_driver_name[23] = 99u8;
__init[1].base.cra_driver_name[24] = 98u8;
__init[1].base.cra_driver_name[25] = 99u8;
__init[1].base.cra_driver_name[26] = 45u8;
__init[1].base.cra_driver_name[27] = 100u8;
__init[1].base.cra_driver_name[28] = 101u8;
__init[1].base.cra_driver_name[29] = 115u8;
__init[1].base.cra_priority = (300 as i32);
__init[1].base.cra_flags = (((128 as i32)) as u32);
__init[1].base.cra_blocksize = (((8 as i32)) as u32);
__init[1].base.cra_ctxsize = (((216u64)) as u32);
__init[1].base.cra_alignmask = (0 as u32);
__init[1].base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init[2].setkey = Some(_qcrypto_aead_setkey);
__init[2].setauthsize = Some(_qcrypto_aead_setauthsize);
__init[2].encrypt = Some(_qcrypto_aead_encrypt_3des_cbc);
__init[2].decrypt = Some(_qcrypto_aead_decrypt_3des_cbc);
__init[2].init = Some(_qcrypto_cra_aead_sha1_init);
__init[2].exit = Some(_qcrypto_cra_aead_exit);
__init[2].ivsize = (((8 as i32)) as u32);
__init[2].maxauthsize = (((20 as i32)) as u32);
__init[2].base.cra_name[0] = 97u8;
__init[2].base.cra_name[1] = 117u8;
__init[2].base.cra_name[2] = 116u8;
__init[2].base.cra_name[3] = 104u8;
__init[2].base.cra_name[4] = 101u8;
__init[2].base.cra_name[5] = 110u8;
__init[2].base.cra_name[6] = 99u8;
__init[2].base.cra_name[7] = 40u8;
__init[2].base.cra_name[8] = 104u8;
__init[2].base.cra_name[9] = 109u8;
__init[2].base.cra_name[10] = 97u8;
__init[2].base.cra_name[11] = 99u8;
__init[2].base.cra_name[12] = 40u8;
__init[2].base.cra_name[13] = 115u8;
__init[2].base.cra_name[14] = 104u8;
__init[2].base.cra_name[15] = 97u8;
__init[2].base.cra_name[16] = 49u8;
__init[2].base.cra_name[17] = 41u8;
__init[2].base.cra_name[18] = 44u8;
__init[2].base.cra_name[19] = 99u8;
__init[2].base.cra_name[20] = 98u8;
__init[2].base.cra_name[21] = 99u8;
__init[2].base.cra_name[22] = 40u8;
__init[2].base.cra_name[23] = 100u8;
__init[2].base.cra_name[24] = 101u8;
__init[2].base.cra_name[25] = 115u8;
__init[2].base.cra_name[26] = 51u8;
__init[2].base.cra_name[27] = 95u8;
__init[2].base.cra_name[28] = 101u8;
__init[2].base.cra_name[29] = 100u8;
__init[2].base.cra_name[30] = 101u8;
__init[2].base.cra_name[31] = 41u8;
__init[2].base.cra_name[32] = 41u8;
__init[2].base.cra_driver_name[0] = 113u8;
__init[2].base.cra_driver_name[1] = 99u8;
__init[2].base.cra_driver_name[2] = 114u8;
__init[2].base.cra_driver_name[3] = 121u8;
__init[2].base.cra_driver_name[4] = 112u8;
__init[2].base.cra_driver_name[5] = 116u8;
__init[2].base.cra_driver_name[6] = 111u8;
__init[2].base.cra_driver_name[7] = 45u8;
__init[2].base.cra_driver_name[8] = 97u8;
__init[2].base.cra_driver_name[9] = 101u8;
__init[2].base.cra_driver_name[10] = 97u8;
__init[2].base.cra_driver_name[11] = 100u8;
__init[2].base.cra_driver_name[12] = 45u8;
__init[2].base.cra_driver_name[13] = 104u8;
__init[2].base.cra_driver_name[14] = 109u8;
__init[2].base.cra_driver_name[15] = 97u8;
__init[2].base.cra_driver_name[16] = 99u8;
__init[2].base.cra_driver_name[17] = 45u8;
__init[2].base.cra_driver_name[18] = 115u8;
__init[2].base.cra_driver_name[19] = 104u8;
__init[2].base.cra_driver_name[20] = 97u8;
__init[2].base.cra_driver_name[21] = 49u8;
__init[2].base.cra_driver_name[22] = 45u8;
__init[2].base.cra_driver_name[23] = 99u8;
__init[2].base.cra_driver_name[24] = 98u8;
__init[2].base.cra_driver_name[25] = 99u8;
__init[2].base.cra_driver_name[26] = 45u8;
__init[2].base.cra_driver_name[27] = 51u8;
__init[2].base.cra_driver_name[28] = 100u8;
__init[2].base.cra_driver_name[29] = 101u8;
__init[2].base.cra_driver_name[30] = 115u8;
__init[2].base.cra_priority = (300 as i32);
__init[2].base.cra_flags = (((128 as i32)) as u32);
__init[2].base.cra_blocksize = (((8 as i32)) as u32);
__init[2].base.cra_ctxsize = (((216u64)) as u32);
__init[2].base.cra_alignmask = (0 as u32);
__init[2].base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init } };
    pub static mut _qcrypto_aead_sha256_hmac_algos: [aead_alg; 3] = unsafe { { let mut __init: [aead_alg; 3] = core::mem::zeroed();
__init[0].setkey = Some(_qcrypto_aead_setkey);
__init[0].setauthsize = Some(_qcrypto_aead_setauthsize);
__init[0].encrypt = Some(_qcrypto_aead_encrypt_aes_cbc);
__init[0].decrypt = Some(_qcrypto_aead_decrypt_aes_cbc);
__init[0].init = Some(_qcrypto_cra_aead_aes_sha256_init);
__init[0].exit = Some(_qcrypto_cra_aead_aes_exit);
__init[0].ivsize = (((16 as i32)) as u32);
__init[0].maxauthsize = (((32 as i32)) as u32);
__init[0].base.cra_name[0] = 97u8;
__init[0].base.cra_name[1] = 117u8;
__init[0].base.cra_name[2] = 116u8;
__init[0].base.cra_name[3] = 104u8;
__init[0].base.cra_name[4] = 101u8;
__init[0].base.cra_name[5] = 110u8;
__init[0].base.cra_name[6] = 99u8;
__init[0].base.cra_name[7] = 40u8;
__init[0].base.cra_name[8] = 104u8;
__init[0].base.cra_name[9] = 109u8;
__init[0].base.cra_name[10] = 97u8;
__init[0].base.cra_name[11] = 99u8;
__init[0].base.cra_name[12] = 40u8;
__init[0].base.cra_name[13] = 115u8;
__init[0].base.cra_name[14] = 104u8;
__init[0].base.cra_name[15] = 97u8;
__init[0].base.cra_name[16] = 50u8;
__init[0].base.cra_name[17] = 53u8;
__init[0].base.cra_name[18] = 54u8;
__init[0].base.cra_name[19] = 41u8;
__init[0].base.cra_name[20] = 44u8;
__init[0].base.cra_name[21] = 99u8;
__init[0].base.cra_name[22] = 98u8;
__init[0].base.cra_name[23] = 99u8;
__init[0].base.cra_name[24] = 40u8;
__init[0].base.cra_name[25] = 97u8;
__init[0].base.cra_name[26] = 101u8;
__init[0].base.cra_name[27] = 115u8;
__init[0].base.cra_name[28] = 41u8;
__init[0].base.cra_name[29] = 41u8;
__init[0].base.cra_driver_name[0] = 113u8;
__init[0].base.cra_driver_name[1] = 99u8;
__init[0].base.cra_driver_name[2] = 114u8;
__init[0].base.cra_driver_name[3] = 121u8;
__init[0].base.cra_driver_name[4] = 112u8;
__init[0].base.cra_driver_name[5] = 116u8;
__init[0].base.cra_driver_name[6] = 111u8;
__init[0].base.cra_driver_name[7] = 45u8;
__init[0].base.cra_driver_name[8] = 97u8;
__init[0].base.cra_driver_name[9] = 101u8;
__init[0].base.cra_driver_name[10] = 97u8;
__init[0].base.cra_driver_name[11] = 100u8;
__init[0].base.cra_driver_name[12] = 45u8;
__init[0].base.cra_driver_name[13] = 104u8;
__init[0].base.cra_driver_name[14] = 109u8;
__init[0].base.cra_driver_name[15] = 97u8;
__init[0].base.cra_driver_name[16] = 99u8;
__init[0].base.cra_driver_name[17] = 45u8;
__init[0].base.cra_driver_name[18] = 115u8;
__init[0].base.cra_driver_name[19] = 104u8;
__init[0].base.cra_driver_name[20] = 97u8;
__init[0].base.cra_driver_name[21] = 50u8;
__init[0].base.cra_driver_name[22] = 53u8;
__init[0].base.cra_driver_name[23] = 54u8;
__init[0].base.cra_driver_name[24] = 45u8;
__init[0].base.cra_driver_name[25] = 99u8;
__init[0].base.cra_driver_name[26] = 98u8;
__init[0].base.cra_driver_name[27] = 99u8;
__init[0].base.cra_driver_name[28] = 45u8;
__init[0].base.cra_driver_name[29] = 97u8;
__init[0].base.cra_driver_name[30] = 101u8;
__init[0].base.cra_driver_name[31] = 115u8;
__init[0].base.cra_priority = (300 as i32);
__init[0].base.cra_flags = (((128 as i32)) as u32);
__init[0].base.cra_blocksize = (((16 as i32)) as u32);
__init[0].base.cra_ctxsize = (((216u64)) as u32);
__init[0].base.cra_alignmask = (0 as u32);
__init[0].base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init[1].setkey = Some(_qcrypto_aead_setkey);
__init[1].setauthsize = Some(_qcrypto_aead_setauthsize);
__init[1].encrypt = Some(_qcrypto_aead_encrypt_des_cbc);
__init[1].decrypt = Some(_qcrypto_aead_decrypt_des_cbc);
__init[1].init = Some(_qcrypto_cra_aead_sha256_init);
__init[1].exit = Some(_qcrypto_cra_aead_exit);
__init[1].ivsize = (((8 as i32)) as u32);
__init[1].maxauthsize = (((32 as i32)) as u32);
__init[1].base.cra_name[0] = 97u8;
__init[1].base.cra_name[1] = 117u8;
__init[1].base.cra_name[2] = 116u8;
__init[1].base.cra_name[3] = 104u8;
__init[1].base.cra_name[4] = 101u8;
__init[1].base.cra_name[5] = 110u8;
__init[1].base.cra_name[6] = 99u8;
__init[1].base.cra_name[7] = 40u8;
__init[1].base.cra_name[8] = 104u8;
__init[1].base.cra_name[9] = 109u8;
__init[1].base.cra_name[10] = 97u8;
__init[1].base.cra_name[11] = 99u8;
__init[1].base.cra_name[12] = 40u8;
__init[1].base.cra_name[13] = 115u8;
__init[1].base.cra_name[14] = 104u8;
__init[1].base.cra_name[15] = 97u8;
__init[1].base.cra_name[16] = 50u8;
__init[1].base.cra_name[17] = 53u8;
__init[1].base.cra_name[18] = 54u8;
__init[1].base.cra_name[19] = 41u8;
__init[1].base.cra_name[20] = 44u8;
__init[1].base.cra_name[21] = 99u8;
__init[1].base.cra_name[22] = 98u8;
__init[1].base.cra_name[23] = 99u8;
__init[1].base.cra_name[24] = 40u8;
__init[1].base.cra_name[25] = 100u8;
__init[1].base.cra_name[26] = 101u8;
__init[1].base.cra_name[27] = 115u8;
__init[1].base.cra_name[28] = 41u8;
__init[1].base.cra_name[29] = 41u8;
__init[1].base.cra_driver_name[0] = 113u8;
__init[1].base.cra_driver_name[1] = 99u8;
__init[1].base.cra_driver_name[2] = 114u8;
__init[1].base.cra_driver_name[3] = 121u8;
__init[1].base.cra_driver_name[4] = 112u8;
__init[1].base.cra_driver_name[5] = 116u8;
__init[1].base.cra_driver_name[6] = 111u8;
__init[1].base.cra_driver_name[7] = 45u8;
__init[1].base.cra_driver_name[8] = 97u8;
__init[1].base.cra_driver_name[9] = 101u8;
__init[1].base.cra_driver_name[10] = 97u8;
__init[1].base.cra_driver_name[11] = 100u8;
__init[1].base.cra_driver_name[12] = 45u8;
__init[1].base.cra_driver_name[13] = 104u8;
__init[1].base.cra_driver_name[14] = 109u8;
__init[1].base.cra_driver_name[15] = 97u8;
__init[1].base.cra_driver_name[16] = 99u8;
__init[1].base.cra_driver_name[17] = 45u8;
__init[1].base.cra_driver_name[18] = 115u8;
__init[1].base.cra_driver_name[19] = 104u8;
__init[1].base.cra_driver_name[20] = 97u8;
__init[1].base.cra_driver_name[21] = 50u8;
__init[1].base.cra_driver_name[22] = 53u8;
__init[1].base.cra_driver_name[23] = 54u8;
__init[1].base.cra_driver_name[24] = 45u8;
__init[1].base.cra_driver_name[25] = 99u8;
__init[1].base.cra_driver_name[26] = 98u8;
__init[1].base.cra_driver_name[27] = 99u8;
__init[1].base.cra_driver_name[28] = 45u8;
__init[1].base.cra_driver_name[29] = 100u8;
__init[1].base.cra_driver_name[30] = 101u8;
__init[1].base.cra_driver_name[31] = 115u8;
__init[1].base.cra_priority = (300 as i32);
__init[1].base.cra_flags = (((128 as i32)) as u32);
__init[1].base.cra_blocksize = (((8 as i32)) as u32);
__init[1].base.cra_ctxsize = (((216u64)) as u32);
__init[1].base.cra_alignmask = (0 as u32);
__init[1].base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init[2].setkey = Some(_qcrypto_aead_setkey);
__init[2].setauthsize = Some(_qcrypto_aead_setauthsize);
__init[2].encrypt = Some(_qcrypto_aead_encrypt_3des_cbc);
__init[2].decrypt = Some(_qcrypto_aead_decrypt_3des_cbc);
__init[2].init = Some(_qcrypto_cra_aead_sha256_init);
__init[2].exit = Some(_qcrypto_cra_aead_exit);
__init[2].ivsize = (((8 as i32)) as u32);
__init[2].maxauthsize = (((32 as i32)) as u32);
__init[2].base.cra_name[0] = 97u8;
__init[2].base.cra_name[1] = 117u8;
__init[2].base.cra_name[2] = 116u8;
__init[2].base.cra_name[3] = 104u8;
__init[2].base.cra_name[4] = 101u8;
__init[2].base.cra_name[5] = 110u8;
__init[2].base.cra_name[6] = 99u8;
__init[2].base.cra_name[7] = 40u8;
__init[2].base.cra_name[8] = 104u8;
__init[2].base.cra_name[9] = 109u8;
__init[2].base.cra_name[10] = 97u8;
__init[2].base.cra_name[11] = 99u8;
__init[2].base.cra_name[12] = 40u8;
__init[2].base.cra_name[13] = 115u8;
__init[2].base.cra_name[14] = 104u8;
__init[2].base.cra_name[15] = 97u8;
__init[2].base.cra_name[16] = 50u8;
__init[2].base.cra_name[17] = 53u8;
__init[2].base.cra_name[18] = 54u8;
__init[2].base.cra_name[19] = 41u8;
__init[2].base.cra_name[20] = 44u8;
__init[2].base.cra_name[21] = 99u8;
__init[2].base.cra_name[22] = 98u8;
__init[2].base.cra_name[23] = 99u8;
__init[2].base.cra_name[24] = 40u8;
__init[2].base.cra_name[25] = 100u8;
__init[2].base.cra_name[26] = 101u8;
__init[2].base.cra_name[27] = 115u8;
__init[2].base.cra_name[28] = 51u8;
__init[2].base.cra_name[29] = 95u8;
__init[2].base.cra_name[30] = 101u8;
__init[2].base.cra_name[31] = 100u8;
__init[2].base.cra_name[32] = 101u8;
__init[2].base.cra_name[33] = 41u8;
__init[2].base.cra_name[34] = 41u8;
__init[2].base.cra_driver_name[0] = 113u8;
__init[2].base.cra_driver_name[1] = 99u8;
__init[2].base.cra_driver_name[2] = 114u8;
__init[2].base.cra_driver_name[3] = 121u8;
__init[2].base.cra_driver_name[4] = 112u8;
__init[2].base.cra_driver_name[5] = 116u8;
__init[2].base.cra_driver_name[6] = 111u8;
__init[2].base.cra_driver_name[7] = 45u8;
__init[2].base.cra_driver_name[8] = 97u8;
__init[2].base.cra_driver_name[9] = 101u8;
__init[2].base.cra_driver_name[10] = 97u8;
__init[2].base.cra_driver_name[11] = 100u8;
__init[2].base.cra_driver_name[12] = 45u8;
__init[2].base.cra_driver_name[13] = 104u8;
__init[2].base.cra_driver_name[14] = 109u8;
__init[2].base.cra_driver_name[15] = 97u8;
__init[2].base.cra_driver_name[16] = 99u8;
__init[2].base.cra_driver_name[17] = 45u8;
__init[2].base.cra_driver_name[18] = 115u8;
__init[2].base.cra_driver_name[19] = 104u8;
__init[2].base.cra_driver_name[20] = 97u8;
__init[2].base.cra_driver_name[21] = 50u8;
__init[2].base.cra_driver_name[22] = 53u8;
__init[2].base.cra_driver_name[23] = 54u8;
__init[2].base.cra_driver_name[24] = 45u8;
__init[2].base.cra_driver_name[25] = 99u8;
__init[2].base.cra_driver_name[26] = 98u8;
__init[2].base.cra_driver_name[27] = 99u8;
__init[2].base.cra_driver_name[28] = 45u8;
__init[2].base.cra_driver_name[29] = 51u8;
__init[2].base.cra_driver_name[30] = 100u8;
__init[2].base.cra_driver_name[31] = 101u8;
__init[2].base.cra_driver_name[32] = 115u8;
__init[2].base.cra_priority = (300 as i32);
__init[2].base.cra_flags = (((128 as i32)) as u32);
__init[2].base.cra_blocksize = (((8 as i32)) as u32);
__init[2].base.cra_ctxsize = (((216u64)) as u32);
__init[2].base.cra_alignmask = (0 as u32);
__init[2].base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init } };
    pub static mut _qcrypto_aead_ccm_algo: aead_alg = unsafe { { let mut __init: aead_alg = core::mem::zeroed();
__init.setkey = Some(_qcrypto_aead_ccm_setkey);
__init.setauthsize = Some(_qcrypto_aead_ccm_setauthsize);
__init.encrypt = Some(_qcrypto_aead_encrypt_aes_ccm);
__init.decrypt = Some(_qcrypto_aead_decrypt_aes_ccm);
__init.init = Some(_qcrypto_cra_aead_ccm_init);
__init.exit = Some(_qcrypto_cra_aead_exit);
__init.ivsize = (((16 as i32)) as u32);
__init.maxauthsize = (((16 as i32)) as u32);
__init.base.cra_name[0] = 99u8;
__init.base.cra_name[1] = 99u8;
__init.base.cra_name[2] = 109u8;
__init.base.cra_name[3] = 40u8;
__init.base.cra_name[4] = 97u8;
__init.base.cra_name[5] = 101u8;
__init.base.cra_name[6] = 115u8;
__init.base.cra_name[7] = 41u8;
__init.base.cra_driver_name[0] = 113u8;
__init.base.cra_driver_name[1] = 99u8;
__init.base.cra_driver_name[2] = 114u8;
__init.base.cra_driver_name[3] = 121u8;
__init.base.cra_driver_name[4] = 112u8;
__init.base.cra_driver_name[5] = 116u8;
__init.base.cra_driver_name[6] = 111u8;
__init.base.cra_driver_name[7] = 45u8;
__init.base.cra_driver_name[8] = 97u8;
__init.base.cra_driver_name[9] = 101u8;
__init.base.cra_driver_name[10] = 115u8;
__init.base.cra_driver_name[11] = 45u8;
__init.base.cra_driver_name[12] = 99u8;
__init.base.cra_driver_name[13] = 99u8;
__init.base.cra_driver_name[14] = 109u8;
__init.base.cra_priority = (300 as i32);
__init.base.cra_flags = (((128 as i32)) as u32);
__init.base.cra_blocksize = (((16 as i32)) as u32);
__init.base.cra_ctxsize = (((216u64)) as u32);
__init.base.cra_alignmask = (0 as u32);
__init.base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init } };
    pub static mut _qcrypto_aead_rfc4309_ccm_algo: aead_alg = unsafe { { let mut __init: aead_alg = core::mem::zeroed();
__init.setkey = Some(_qcrypto_aead_rfc4309_ccm_setkey);
__init.setauthsize = Some(_qcrypto_aead_rfc4309_ccm_setauthsize);
__init.encrypt = Some(_qcrypto_aead_rfc4309_enc_aes_ccm);
__init.decrypt = Some(_qcrypto_aead_rfc4309_dec_aes_ccm);
__init.init = Some(_qcrypto_cra_aead_rfc4309_ccm_init);
__init.exit = Some(_qcrypto_cra_aead_exit);
__init.ivsize = (((8 as i32)) as u32);
__init.maxauthsize = (((16 as i32)) as u32);
__init.base.cra_name[0] = 114u8;
__init.base.cra_name[1] = 102u8;
__init.base.cra_name[2] = 99u8;
__init.base.cra_name[3] = 52u8;
__init.base.cra_name[4] = 51u8;
__init.base.cra_name[5] = 48u8;
__init.base.cra_name[6] = 57u8;
__init.base.cra_name[7] = 40u8;
__init.base.cra_name[8] = 99u8;
__init.base.cra_name[9] = 99u8;
__init.base.cra_name[10] = 109u8;
__init.base.cra_name[11] = 40u8;
__init.base.cra_name[12] = 97u8;
__init.base.cra_name[13] = 101u8;
__init.base.cra_name[14] = 115u8;
__init.base.cra_name[15] = 41u8;
__init.base.cra_name[16] = 41u8;
__init.base.cra_driver_name[0] = 113u8;
__init.base.cra_driver_name[1] = 99u8;
__init.base.cra_driver_name[2] = 114u8;
__init.base.cra_driver_name[3] = 121u8;
__init.base.cra_driver_name[4] = 112u8;
__init.base.cra_driver_name[5] = 116u8;
__init.base.cra_driver_name[6] = 111u8;
__init.base.cra_driver_name[7] = 45u8;
__init.base.cra_driver_name[8] = 114u8;
__init.base.cra_driver_name[9] = 102u8;
__init.base.cra_driver_name[10] = 99u8;
__init.base.cra_driver_name[11] = 52u8;
__init.base.cra_driver_name[12] = 51u8;
__init.base.cra_driver_name[13] = 48u8;
__init.base.cra_driver_name[14] = 57u8;
__init.base.cra_driver_name[15] = 45u8;
__init.base.cra_driver_name[16] = 97u8;
__init.base.cra_driver_name[17] = 101u8;
__init.base.cra_driver_name[18] = 115u8;
__init.base.cra_driver_name[19] = 45u8;
__init.base.cra_driver_name[20] = 99u8;
__init.base.cra_driver_name[21] = 99u8;
__init.base.cra_driver_name[22] = 109u8;
__init.base.cra_priority = (300 as i32);
__init.base.cra_flags = (((128 as i32)) as u32);
__init.base.cra_blocksize = (((1 as i32)) as u32);
__init.base.cra_ctxsize = (((216u64)) as u32);
__init.base.cra_alignmask = (0 as u32);
__init.base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init } };
    pub static qcrypto_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 113u8;
__init[0].compatible[6] = 99u8;
__init[0].compatible[7] = 114u8;
__init[0].compatible[8] = 121u8;
__init[0].compatible[9] = 112u8;
__init[0].compatible[10] = 116u8;
__init[0].compatible[11] = 111u8;
__init } };
    pub static mut __qcrypto: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(_qcrypto_probe);
__init.remove = Some(_qcrypto_remove);
__init.suspend = Some(_qcrypto_suspend);
__init.resume = Some(_qcrypto_resume);
__init.driver.name = ((b"qcrypto\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (qcrypto_match))) as *const of_device_id);
__init } };
    pub static mut _debug_qcrypto: i32 = 0 as i32;
    pub static _debug_stats_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(_debug_stats_read);
__init.write = Some(_debug_stats_write);
__init } };
}
use __globals::_qcrypto_stat;
use __globals::_debug_dent;
use __globals::_debug_read_buf;
use __globals::_qcrypto_init_assign;
use __globals::qcrypto_dev;
use __globals::_std_init_vector_sha1_uint8;
use __globals::_std_init_vector_sha256_uint8;
use __globals::_qcrypto_ahash_algos;
use __globals::_qcrypto_sha_hmac_algos;
use __globals::_qcrypto_sk_cipher_algos;
use __globals::_qcrypto_sk_cipher_xts_algo;
use __globals::_qcrypto_aead_sha1_hmac_algos;
use __globals::_qcrypto_aead_sha256_hmac_algos;
use __globals::_qcrypto_aead_ccm_algo;
use __globals::_qcrypto_aead_rfc4309_ccm_algo;
use __globals::qcrypto_match;
use __globals::__qcrypto;
use __globals::_debug_qcrypto;
use __globals::_debug_stats_ops;

core::arch::global_asm!(".globl init_module\n.set init_module, _qcrypto_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, _qcrypto_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qcrypto_get_num_engines: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qcrypto_get_num_engines ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qcrypto_get_engine_list: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qcrypto_get_engine_list ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qcrypto_cipher_set_device: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qcrypto_cipher_set_device ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qcrypto_cipher_set_device_hw: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qcrypto_cipher_set_device_hw ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qcrypto_aead_set_device: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qcrypto_aead_set_device ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qcrypto_ahash_set_device: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qcrypto_ahash_set_device ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qcrypto_cipher_set_flag: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qcrypto_cipher_set_flag ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qcrypto_aead_set_flag: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qcrypto_aead_set_flag ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qcrypto_ahash_set_flag: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qcrypto_ahash_set_flag ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qcrypto_cipher_clear_flag: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qcrypto_cipher_clear_flag ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qcrypto_aead_clear_flag: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qcrypto_aead_clear_flag ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qcrypto_ahash_clear_flag: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qcrypto_ahash_clear_flag ; .previous");

// source line 236
unsafe extern "C" fn qcrypto_alloc_req_control(mut pce: *mut crypto_engine) -> *mut qcrypto_req_control {
    let mut i: i32 = 0 as i32;
    let mut pqcrypto_req_control: *mut qcrypto_req_control = (*(pce)).preq_pool;
    let mut req_count: u32 = 0 as u32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pce)).max_req))) { break '__kf_loop_1; }
            if (!({ let mut __ai_ptr: *mut bool = (((&raw mut (*(pqcrypto_req_control)).in_use)) as *mut bool);
{
}
instrument_atomic_read_write(((__ai_ptr) as *const core::ffi::c_void), (1u64));
{ let mut __ret: bool = (__arch_xchg_mb((((1 as i32)) as u64), ((__ai_ptr) as *mut core::ffi::c_void), (((1u64)) as i32))) != 0;
__ret } })) {
                req_count = ((atomic_inc_return((((&raw mut (*(pce)).req_count)) as *mut atomic_t))) as u32);
                if ((req_count) > ((*(pce)).max_req_used)) {
                    (*(pce)).max_req_used = req_count;
                }
                return pqcrypto_req_control;
            }
            { let __old = pqcrypto_req_control; let __nv = (__old).wrapping_offset(1); pqcrypto_req_control = __nv; __old };
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_req_control);
}

// source line 255
unsafe extern "C" fn qcrypto_free_req_control(mut pce: *mut crypto_engine, mut preq: *mut qcrypto_req_control) {
    (*(preq)).req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_async_request);
    (*(preq)).arsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_resp_ctx);
    if (!({ let mut __ai_ptr: *mut bool = (((&raw mut (*(preq)).in_use)) as *mut bool);
{
}
instrument_atomic_read_write(((__ai_ptr) as *const core::ffi::c_void), (1u64));
{ let mut __ret: bool = (__arch_xchg_mb((0 as u64), ((__ai_ptr) as *mut core::ffi::c_void), (((1u64)) as i32))) != 0;
__ret } })) {
        { {
}
_printk(((b"\x014request info %pK free already\n\0".as_ptr()) as *const u8), preq) };
    } else {
        atomic_dec((((&raw mut (*(pce)).req_count)) as *mut atomic_t));
    }
}

// source line 268
unsafe extern "C" fn find_req_control_for_areq(mut pce: *mut crypto_engine, mut areq: *mut crypto_async_request) -> *mut qcrypto_req_control {
    let mut i: i32 = 0 as i32;
    let mut pqcrypto_req_control: *mut qcrypto_req_control = (*(pce)).preq_pool;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pce)).max_req))) { break '__kf_loop_1; }
            if (((*(pqcrypto_req_control)).req) == (areq)) {
                return pqcrypto_req_control;
            }
            { let __old = pqcrypto_req_control; let __nv = (__old).wrapping_offset(1); pqcrypto_req_control = __nv; __old };
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_req_control);
}

// source line 283
unsafe extern "C" fn qcrypto_init_req_control(mut pce: *mut crypto_engine, mut pqcrypto_req_control: *mut qcrypto_req_control) {
    let mut i: i32 = 0 as i32;
    (*(pce)).preq_pool = pqcrypto_req_control;
    atomic_set((((&raw mut (*(pce)).req_count)) as *mut atomic_t), (0 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pce)).max_req))) { break '__kf_loop_1; }
            (*(pqcrypto_req_control)).index = ((i) as u32);
            (*(pqcrypto_req_control)).in_use = ((0 as i32)) != 0;
            (*(pqcrypto_req_control)).pce = pce;
            { let __old = pqcrypto_req_control; let __nv = (__old).wrapping_offset(1); pqcrypto_req_control = __nv; __old };
        }
    }
}

// source line 298
unsafe extern "C" fn _qrypto_find_pengine_device(mut cp: *mut crypto_priv, mut device: u32) -> *mut crypto_engine {
    let mut entry: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        entry = { {
}
((((((((*((((&raw mut (*(cp)).engine_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut crypto_engine = { {
}
(((((((((*(entry)).elist).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).elist)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cp)).engine_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(entry)).ce_device) == (device)) {
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
    if ((((((entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine)))) && ((((*(entry)).ce_device) != (device))))) || (((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine))))) {
        { {
}
_printk(((b"\x013Device node for CE device %d NOT FOUND!!\n\0".as_ptr()) as *const u8), device) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    }
    return entry;
}

// source line 321
unsafe extern "C" fn _qrypto_find_pengine_device_hw(mut cp: *mut crypto_priv, mut device: u32, mut hw_instance: u32) -> *mut crypto_engine {
    let mut entry: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        entry = { {
}
((((((((*((((&raw mut (*(cp)).engine_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut crypto_engine = { {
}
(((((((((*(entry)).elist).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).elist)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cp)).engine_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(entry)).ce_device) == (device))) && ((((*(entry)).ce_hw_instance) == (hw_instance)))) {
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
    if ((((((entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine)))) && ((((((*(entry)).ce_device) != (device))) || ((((*(entry)).ce_hw_instance) != (hw_instance))))))) || (((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine))))) {
        { {
}
_printk(((b"\x013Device node for CE device %d NOT FOUND!!\n\0".as_ptr()) as *const u8), device) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    }
    return entry;
}

// source line 348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcrypto_get_num_engines() -> i32 {
    let mut cp: *mut crypto_priv = (((&raw mut (qcrypto_dev))) as *mut crypto_priv);
    let mut entry: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut count: i32 = (0 as i32);
    {
        entry = { {
}
((((((((*((((&raw mut (*(cp)).engine_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut crypto_engine = { {
}
(((((((((*(entry)).elist).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).elist)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cp)).engine_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        }
    }
    return count;
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcrypto_get_engine_list(mut num_engines: u64, mut arr: *mut crypto_engine_entry) {
    let mut cp: *mut crypto_priv = (((&raw mut (qcrypto_dev))) as *mut crypto_priv);
    let mut entry: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut arr_index: u64 = (0 as u64);
    {
        entry = { {
}
((((((((*((((&raw mut (*(cp)).engine_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut crypto_engine = { {
}
(((((((((*(entry)).elist).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).elist)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cp)).engine_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            ((*(arr).wrapping_offset((arr_index) as isize))).ce_device = (*(entry)).ce_device;
            ((*(arr).wrapping_offset((arr_index) as isize))).hw_instance = (*(entry)).ce_hw_instance;
            { let __old = arr_index; let __nv = (__old).wrapping_add(1); arr_index = __nv; __old };
            if ((arr_index) >= (num_engines)) {
                break '__kf_loop_1;
            }
        }
    }
}

// source line 526
unsafe extern "C" fn _byte_stream_to_words(mut iv: *mut u32, mut b: *mut u8, mut len: u32) {
    let mut n: u32 = (({ let __a: u64 = ((len) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = n; let __nv = (__old).wrapping_sub(1); n = __nv; __old }; }
            if !(((n) > ((0 as u32)))) { break '__kf_loop_1; }
            (*(iv)) = (((((((((((((((*(b))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)))) | ((((((((((*((b).wrapping_offset(((1 as i32)) as isize)))) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32)))) | ((((((((((*((b).wrapping_offset(((2 as i32)) as isize)))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) as u32)))) | ((((((((*((b).wrapping_offset(((3 as i32)) as isize)))) as i32)) & ((255 as i32)))) as u32)));
            { let __old = b; let __nv = __old.wrapping_offset(((4u64)) as isize); b = __nv; __nv };
            { let __old = iv; let __nv = (__old).wrapping_offset(1); iv = __nv; __old };
        }
    }
    n = (({ let __a: u64 = ((len) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
    if ((n) == ((((3 as i32)) as u32))) {
        (*(iv)) = (((((((((((((*(b))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)))) | ((((((((((*((b).wrapping_offset(((1 as i32)) as isize)))) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32)))) | ((((((((((*((b).wrapping_offset(((2 as i32)) as isize)))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) as u32)));
    } else {
        if ((n) == ((((2 as i32)) as u32))) {
            (*(iv)) = (((((((((((*(b))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)))) | ((((((((((*((b).wrapping_offset(((1 as i32)) as isize)))) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32)));
        } else {
            if ((n) == ((((1 as i32)) as u32))) {
                (*(iv)) = (((((((((*(b))) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32)));
            }
        }
    }
}

// source line 554
unsafe extern "C" fn _words_to_byte_stream(mut iv: *mut u32, mut b: *mut u8, mut len: u32) {
    let mut n: u32 = (({ let __a: u64 = ((len) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = n; let __nv = (__old).wrapping_sub(1); n = __nv; __old }; }
            if !(((n) > ((0 as u32)))) { break '__kf_loop_1; }
            (*({ let __old = b; let __nv = (__old).wrapping_offset(1); b = __nv; __old })) = (((((((*(iv))) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*({ let __old = b; let __nv = (__old).wrapping_offset(1); b = __nv; __old })) = (((((((*(iv))) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*({ let __old = b; let __nv = (__old).wrapping_offset(1); b = __nv; __old })) = (((((((*(iv))) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*({ let __old = b; let __nv = (__old).wrapping_offset(1); b = __nv; __old })) = (((((*(iv))) & ((((255 as i32)) as u32)))) as u8);
            { let __old = iv; let __nv = (__old).wrapping_offset(1); iv = __nv; __old };
        }
    }
    n = (({ let __a: u64 = ((len) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
    if ((n) == ((((3 as i32)) as u32))) {
        (*({ let __old = b; let __nv = (__old).wrapping_offset(1); b = __nv; __old })) = (((((((*(iv))) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*({ let __old = b; let __nv = (__old).wrapping_offset(1); b = __nv; __old })) = (((((((*(iv))) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*(b)) = (((((((*(iv))) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    } else {
        if ((n) == ((((2 as i32)) as u32))) {
            (*({ let __old = b; let __nv = (__old).wrapping_offset(1); b = __nv; __old })) = (((((((*(iv))) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*(b)) = (((((((*(iv))) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        } else {
            if ((n) == ((((1 as i32)) as u32))) {
                (*(b)) = (((((((*(iv))) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            }
        }
    }
}

// source line 579
unsafe extern "C" fn qcrypto_ce_set_bus(mut pengine: *mut crypto_engine, mut high_bw_req: bool) {
    let mut cp: *mut crypto_priv = (*(pengine)).pcp;
    let mut control_flag: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    if ((*(cp)).ce_support).req_bw_before_clk {
        if high_bw_req {
            control_flag = (((2 as i32)) as u32);
        } else {
            control_flag = (((3 as i32)) as u32);
        }
    } else {
        if high_bw_req {
            control_flag = (((1 as i32)) as u32);
        } else {
            control_flag = (((4 as i32)) as u32);
        }
    }
    match ((control_flag) as i128) {
        1 => '__kf_sw_1: {
            ret = qce_enable_clk((*(pengine)).qce);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s Unable enable clk\n\0".as_ptr()) as *const u8), ((b"qcrypto_ce_set_bus\0".as_ptr()) as *const u8)) };
                return;
            }
            ret = icc_set_bw((*(pengine)).icc_path, (((384 as i32)) as u32), (((384 as i32)) as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s Unable to set high bw\n\0".as_ptr()) as *const u8), ((b"qcrypto_ce_set_bus\0".as_ptr()) as *const u8)) };
                ret = qce_disable_clk((*(pengine)).qce);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s Unable disable clk\n\0".as_ptr()) as *const u8), ((b"qcrypto_ce_set_bus\0".as_ptr()) as *const u8)) };
                }
                return;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = icc_set_bw((*(pengine)).icc_path, (((384 as i32)) as u32), (((384 as i32)) as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s Unable to set high bw\n\0".as_ptr()) as *const u8), ((b"qcrypto_ce_set_bus\0".as_ptr()) as *const u8)) };
                return;
            }
            ret = qce_enable_clk((*(pengine)).qce);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s Unable enable clk\n\0".as_ptr()) as *const u8), ((b"qcrypto_ce_set_bus\0".as_ptr()) as *const u8)) };
                ret = icc_set_bw((*(pengine)).icc_path, (0 as u32), (0 as u32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s Unable to set low bw\n\0".as_ptr()) as *const u8), ((b"qcrypto_ce_set_bus\0".as_ptr()) as *const u8)) };
                }
                return;
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret = qce_disable_clk((*(pengine)).qce);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s Unable to disable clk\n\0".as_ptr()) as *const u8), ((b"qcrypto_ce_set_bus\0".as_ptr()) as *const u8)) };
                return;
            }
            ret = icc_set_bw((*(pengine)).icc_path, (0 as u32), (0 as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s Unable to set low bw\n\0".as_ptr()) as *const u8), ((b"qcrypto_ce_set_bus\0".as_ptr()) as *const u8)) };
                ret = qce_enable_clk((*(pengine)).qce);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s Unable enable clk\n\0".as_ptr()) as *const u8), ((b"qcrypto_ce_set_bus\0".as_ptr()) as *const u8)) };
                }
                return;
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = icc_set_bw((*(pengine)).icc_path, (0 as u32), (0 as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s Unable to set low bw\n\0".as_ptr()) as *const u8), ((b"qcrypto_ce_set_bus\0".as_ptr()) as *const u8)) };
                return;
            }
            ret = qce_disable_clk((*(pengine)).qce);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s Unable to disable clk\n\0".as_ptr()) as *const u8), ((b"qcrypto_ce_set_bus\0".as_ptr()) as *const u8)) };
                ret = icc_set_bw((*(pengine)).icc_path, (((384 as i32)) as u32), (((384 as i32)) as u32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s Unable to set high bw\n\0".as_ptr()) as *const u8), ((b"qcrypto_ce_set_bus\0".as_ptr()) as *const u8)) };
                }
                return;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
}

// source line 667
unsafe extern "C" fn qcrypto_bw_reaper_timer_callback(mut data: *mut timer_list) {
    let mut pengine: *mut crypto_engine = { {
}
(((((((data) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((120 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) };
    schedule_work((((&raw mut (*(pengine)).bw_reaper_ws)) as *mut work_struct));
}

// source line 675
unsafe extern "C" fn qcrypto_bw_set_timeout(mut pengine: *mut crypto_engine) {
    ((*(pengine)).bw_reaper_timer).expires = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((1000 as i32)) as u32))));
    mod_timer((((&raw mut (*(pengine)).bw_reaper_timer)) as *mut timer_list), ((*(pengine)).bw_reaper_timer).expires);
}

// source line 683
unsafe extern "C" fn qcrypto_ce_bw_allocate_req(mut pengine: *mut crypto_engine) {
    schedule_work((((&raw mut (*(pengine)).bw_allocate_ws)) as *mut work_struct));
}

// source line 691
unsafe extern "C" fn qcrypto_bw_allocate_work(mut work: *mut work_struct) {
    let mut pengine: *mut crypto_engine = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((192 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) };
    let mut flags: u64 = 0 as u64;
    let mut cp: *mut crypto_priv = (*(pengine)).pcp;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (*(pengine)).bw_state = (((3 as i32)) as u32);
    spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
    qcrypto_ce_set_bus(pengine, ((1 as i32)) != 0);
    qcrypto_bw_set_timeout(pengine);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (*(pengine)).bw_state = (((1 as i32)) as u32);
    (*(pengine)).high_bw_req = ((0 as i32)) != 0;
    { let __lp = ((&raw mut (*(pengine)).active_seq)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(pengine)).check_flag = ((1 as i32)) != 0;
    spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
    _start_qcrypto_process(cp, pengine);
}

// source line 713
unsafe extern "C" fn qcrypto_bw_reaper_work(mut work: *mut work_struct) {
    let mut pengine: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut cp: *mut crypto_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_priv);
    let mut flags: u64 = 0 as u64;
    let mut active_seq: u32 = 0 as u32;
    let mut restart: bool = false;
    '__lbl_ret: {
        pengine = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) };
        cp = (*(pengine)).pcp;
        restart = ((0 as i32)) != 0;
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        active_seq = (*(pengine)).active_seq;
        if (((((*(pengine)).bw_state) == ((((1 as i32)) as u32)))) && (((active_seq) == ((*(pengine)).last_active_seq)))) {
            if ((atomic_read((((((&raw mut (*(pengine)).req_count)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32))) {
                if (*(pengine)).check_flag {
                    { {
}
_dev_warn((((((&raw mut (*((*(pengine)).pdev)).dev)) as *mut device)) as *const device), ((b"The engine appears to be stuck seq %d.\n\0".as_ptr()) as *const u8), active_seq);
 };
                }
                (*(pengine)).check_flag = ((0 as i32)) != 0;
                break '__lbl_ret;
            }
            (*(pengine)).bw_state = (((2 as i32)) as u32);
            spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
            qcrypto_ce_set_bus(pengine, ((0 as i32)) != 0);
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            if (*(pengine)).high_bw_req {
                (*(pengine)).bw_state = (((3 as i32)) as u32);
                spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
                qcrypto_ce_set_bus(pengine, ((1 as i32)) != 0);
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                (*(pengine)).bw_state = (((1 as i32)) as u32);
                (*(pengine)).high_bw_req = ((0 as i32)) != 0;
                restart = ((1 as i32)) != 0;
            } else {
                (*(pengine)).bw_state = (0 as u32);
            }
        }
    } // label: ret
    (*(pengine)).last_active_seq = active_seq;
    spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
    if restart {
        _start_qcrypto_process(cp, pengine);
    }
    if (((*(pengine)).bw_state) != ((0 as u32))) {
        qcrypto_bw_set_timeout(pengine);
    }
}

// source line 766
unsafe extern "C" fn qcrypto_count_sg(mut sg: *mut scatterlist, mut nbytes: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: *mut scatterlist = sg_next(sg); sg = __v; __v } }; }
            if !(((((nbytes) > ((0 as i32)))) && (((sg) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist)))))) { break '__kf_loop_1; }
            { let __old = nbytes; let __nv = __old.wrapping_sub((((*(sg)).length) as i32)); nbytes = __nv; __nv };
        }
    }
    return i;
}

// source line 776
unsafe extern "C" fn qcrypto_sg_copy_from_buffer(mut sgl: *mut scatterlist, mut nents: u32, mut buf: *mut core::ffi::c_void, mut buflen: u64) -> u64 {
    let mut i: i32 = 0 as i32;
    let mut offset: u64 = 0 as u64;
    let mut len: u64 = 0 as u64;
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: u64 = (0 as u64); offset = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < (nents))) { break '__kf_loop_1; }
            len = sg_copy_from_buffer(sgl, (((1 as i32)) as u32), ((buf) as *const core::ffi::c_void), buflen);
            { let __old = buf; let __nv = (((__old) as *mut u8).wrapping_offset((len) as isize) as *mut core::ffi::c_void); buf = __nv; __nv };
            { let __old = buflen; let __nv = __old.wrapping_sub(len); buflen = __nv; __nv };
            { let __old = offset; let __nv = __old.wrapping_add(len); offset = __nv; __nv };
            sgl = sg_next(sgl);
        }
    }
    return offset;
}

// source line 793
unsafe extern "C" fn qcrypto_sg_copy_to_buffer(mut sgl: *mut scatterlist, mut nents: u32, mut buf: *mut core::ffi::c_void, mut buflen: u64) -> u64 {
    let mut i: i32 = 0 as i32;
    let mut offset: u64 = 0 as u64;
    let mut len: u64 = 0 as u64;
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: u64 = (0 as u64); offset = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < (nents))) { break '__kf_loop_1; }
            len = sg_copy_to_buffer(sgl, (((1 as i32)) as u32), buf, buflen);
            { let __old = buf; let __nv = (((__old) as *mut u8).wrapping_offset((len) as isize) as *mut core::ffi::c_void); buf = __nv; __nv };
            { let __old = buflen; let __nv = __old.wrapping_sub(len); buflen = __nv; __nv };
            { let __old = offset; let __nv = __old.wrapping_add(len); offset = __nv; __nv };
            sgl = sg_next(sgl);
        }
    }
    return offset;
}

// source line 809
unsafe extern "C" fn _qcrypto_sha_alg_alloc(mut cp: *mut crypto_priv, mut template: *mut ahash_alg) -> *mut qcrypto_alg {
    let mut q_alg: *mut qcrypto_alg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_alg);
    q_alg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1464u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1464u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qcrypto_alg);
    if (!(!(q_alg).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut qcrypto_alg);
    }
    (*(q_alg)).alg_type = (((1 as i32)) as u32);
    (*(q_alg)).sha_alg = (*(template));
    (*(q_alg)).cp = cp;
    return q_alg;
}

// source line 825
unsafe extern "C" fn _qcrypto_cipher_alg_alloc(mut cp: *mut crypto_priv, mut template: *mut skcipher_alg) -> *mut qcrypto_alg {
    let mut q_alg: *mut qcrypto_alg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_alg);
    q_alg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1464u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1464u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qcrypto_alg);
    if (!(!(q_alg).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut qcrypto_alg);
    }
    (*(q_alg)).alg_type = (0 as u32);
    (*(q_alg)).cipher_alg = (*(template));
    (*(q_alg)).cp = cp;
    return q_alg;
}

// source line 841
unsafe extern "C" fn _qcrypto_aead_alg_alloc(mut cp: *mut crypto_priv, mut template: *mut aead_alg) -> *mut qcrypto_alg {
    let mut q_alg: *mut qcrypto_alg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_alg);
    q_alg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1464u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1464u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qcrypto_alg);
    if (!(!(q_alg).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut qcrypto_alg);
    }
    (*(q_alg)).alg_type = (((2 as i32)) as u32);
    (*(q_alg)).aead_alg = (*(template));
    (*(q_alg)).cp = cp;
    return q_alg;
}

// source line 857
unsafe extern "C" fn _qcrypto_cipher_ctx_init(mut ctx: *mut qcrypto_cipher_ctx, mut q_alg: *mut qcrypto_alg) -> i32 {
    if (((!(!(ctx).is_null()))) || ((!(!(q_alg).is_null())))) {
        { {
}
_printk(((b"\x013ctx or q_alg is NULL\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(ctx)).flags = (0 as u32);
    (*(ctx)).cp = (*(q_alg)).cp;
    get_random_bytes((((((&raw mut (*(ctx)).iv)) as *mut u8)) as *mut core::ffi::c_void), (((16 as i32)) as u64));
    if _qcrypto_init_assign {
        (*(ctx)).pengine = _qcrypto_static_assign_engine((*(ctx)).cp);
        if (((*(ctx)).pengine) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine))) {
            return ((19 as i32)).wrapping_neg();
        }
    } else {
        (*(ctx)).pengine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    }
    INIT_LIST_HEAD((((&raw mut (*(ctx)).rsp_queue)) as *mut list_head));
    (*(ctx)).auth_alg = (((5 as i32)) as u32);
    return (0 as i32);
}

// source line 880
unsafe extern "C" fn _qcrypto_ahash_cra_init(mut tfm: *mut crypto_tfm) -> i32 {
    let mut ahash: *mut crypto_ahash = __crypto_ahash_cast(tfm);
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(tfm)) as *mut qcrypto_sha_ctx);
    let mut alg: *mut ahash_alg = { {
}
(((((((crypto_hash_alg_common(ahash)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ahash_alg) };
    let mut q_alg: *mut qcrypto_alg = { {
}
(((((((alg) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((496 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcrypto_alg) };
    crypto_ahash_set_reqsize(ahash, (((472u64)) as u32));
    (*(sha_ctx)).cp = (*(q_alg)).cp;
    (*(sha_ctx)).flags = (0 as u32);
    (*(sha_ctx)).ahash_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request);
    if _qcrypto_init_assign {
        (*(sha_ctx)).pengine = _qcrypto_static_assign_engine((*(sha_ctx)).cp);
        if (((*(sha_ctx)).pengine) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine))) {
            return ((19 as i32)).wrapping_neg();
        }
    } else {
        (*(sha_ctx)).pengine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    }
    INIT_LIST_HEAD((((&raw mut (*(sha_ctx)).rsp_queue)) as *mut list_head));
    return (0 as i32);
}

// source line 904
unsafe extern "C" fn _qcrypto_ahash_cra_exit(mut tfm: *mut crypto_tfm) {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(tfm)) as *mut qcrypto_sha_ctx);
    if (!((list_empty((((((&raw mut (*(sha_ctx)).rsp_queue)) as *mut list_head)) as *const list_head))) != 0)) {
        { {
}
_printk(((b"\x013%s: requests still outstanding\n\0".as_ptr()) as *const u8), ((b"_qcrypto_ahash_cra_exit\0".as_ptr()) as *const u8)) };
    }
    if (((*(sha_ctx)).ahash_req) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request))) {
        ahash_request_free((*(sha_ctx)).ahash_req);
        (*(sha_ctx)).ahash_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request);
    }
}

// source line 923
unsafe extern "C" fn _qcrypto_ahash_hmac_cra_init(mut tfm: *mut crypto_tfm) -> i32 {
    let mut ahash: *mut crypto_ahash = __crypto_ahash_cast(tfm);
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(tfm)) as *mut qcrypto_sha_ctx);
    let mut ret: i32 = (0 as i32);
    ret = _qcrypto_ahash_cra_init(tfm);
    if (ret) != 0 {
        return ret;
    }
    (*(sha_ctx)).ahash_req = { { let mut _res: *mut ahash_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = ahash_request_alloc_noprof(ahash, (3264 as u32));
    {
    }
} else {
    _res = ahash_request_alloc_noprof(ahash, (3264 as u32));
}
_res } };
    if (((*(sha_ctx)).ahash_req) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request))) {
        _qcrypto_ahash_cra_exit(tfm);
        return ((12 as i32)).wrapping_neg();
    }
    init_completion((((&raw mut (*(sha_ctx)).ahash_req_complete)) as *mut completion));
    ahash_request_set_callback((*(sha_ctx)).ahash_req, (((1024 as i32)) as u32), Some(_crypto_sha_hmac_ahash_req_complete), (((((&raw mut (*(sha_ctx)).ahash_req_complete)) as *mut completion)) as *mut core::ffi::c_void));
    crypto_ahash_clear_flags(ahash, (((!((0 as i32)))) as u32));
    return (0 as i32);
}

// source line 949
unsafe extern "C" fn _qcrypto_skcipher_init(mut tfm: *mut crypto_skcipher) -> i32 {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut alg: *mut skcipher_alg = crypto_skcipher_alg(tfm);
    let mut q_alg: *mut qcrypto_alg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_alg);
    q_alg = { {
}
(((((((alg) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcrypto_alg) };
    crypto_skcipher_set_reqsize(tfm, (((456u64)) as u32));
    return _qcrypto_cipher_ctx_init(ctx, q_alg);
}

// source line 961
unsafe extern "C" fn _qcrypto_aes_skcipher_init(mut tfm: *mut crypto_skcipher) -> i32 {
    let mut name: *const u8 = crypto_tfm_alg_name((((&raw mut (*(tfm)).base)) as *mut crypto_tfm));
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut ret: i32 = 0 as i32;
    let mut cp: *mut crypto_priv = (((&raw mut (qcrypto_dev))) as *mut crypto_priv);
    if ((*(cp)).ce_support).use_sw_aes_cbc_ecb_ctr_algo {
        (*(ctx)).cipher_aes192_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_sync_skcipher);
        return _qcrypto_skcipher_init(tfm);
    }
    (*(ctx)).cipher_aes192_fb = crypto_alloc_sync_skcipher(name, (0 as u32), (((384 as i32)) as u32));
    if __kforge_is_err((((*(ctx)).cipher_aes192_fb) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013Error allocating fallback algo %s\n\0".as_ptr()) as *const u8), name) };
        ret = ((__kforge_ptr_err((((*(ctx)).cipher_aes192_fb) as *const core::ffi::c_void))) as i32);
        (*(ctx)).cipher_aes192_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_sync_skcipher);
        return ret;
    }
    return _qcrypto_skcipher_init(tfm);
}

// source line 983
unsafe extern "C" fn _qcrypto_aead_cra_init(mut tfm: *mut crypto_aead) -> i32 {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_aead_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut aeadalg: *mut aead_alg = crypto_aead_alg(tfm);
    let mut q_alg: *mut qcrypto_alg = { {
}
(((((((aeadalg) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((992 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcrypto_alg) };
    return _qcrypto_cipher_ctx_init(ctx, q_alg);
}

// source line 992
unsafe extern "C" fn _qcrypto_cra_aead_sha1_init(mut tfm: *mut crypto_aead) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_aead_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    crypto_aead_set_reqsize(tfm, (((456u64)) as u32));
    rc = _qcrypto_aead_cra_init(tfm);
    (*(ctx)).auth_alg = (((2 as i32)) as u32);
    return rc;
}

// source line 1003
unsafe extern "C" fn _qcrypto_cra_aead_sha256_init(mut tfm: *mut crypto_aead) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_aead_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    crypto_aead_set_reqsize(tfm, (((456u64)) as u32));
    rc = _qcrypto_aead_cra_init(tfm);
    (*(ctx)).auth_alg = (((3 as i32)) as u32);
    return rc;
}

// source line 1014
unsafe extern "C" fn _qcrypto_cra_aead_ccm_init(mut tfm: *mut crypto_aead) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_aead_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    crypto_aead_set_reqsize(tfm, (((456u64)) as u32));
    rc = _qcrypto_aead_cra_init(tfm);
    (*(ctx)).auth_alg = (((4 as i32)) as u32);
    return rc;
}

// source line 1025
unsafe extern "C" fn _qcrypto_cra_aead_rfc4309_ccm_init(mut tfm: *mut crypto_aead) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_aead_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    crypto_aead_set_reqsize(tfm, (((456u64)) as u32));
    rc = _qcrypto_aead_cra_init(tfm);
    (*(ctx)).auth_alg = (((4 as i32)) as u32);
    return rc;
}

// source line 1036
unsafe extern "C" fn _qcrypto_cra_aead_aes_sha1_init(mut tfm: *mut crypto_aead) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_aead_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (((&raw mut (qcrypto_dev))) as *mut crypto_priv);
    crypto_aead_set_reqsize(tfm, (((456u64)) as u32));
    rc = _qcrypto_aead_cra_init(tfm);
    if (rc) != 0 {
        return rc;
    }
    (*(ctx)).cipher_aes192_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_sync_skcipher);
    (*(ctx)).ahash_aead_aes192_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_ahash);
    if (!(((*(cp)).ce_support).aes_key_192)) {
        (*(ctx)).cipher_aes192_fb = crypto_alloc_sync_skcipher(((b"cbc(aes)\0".as_ptr()) as *const u8), (0 as u32), (0 as u32));
        if __kforge_is_err((((*(ctx)).cipher_aes192_fb) as *const core::ffi::c_void)) {
            (*(ctx)).cipher_aes192_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_sync_skcipher);
        } else {
            (*(ctx)).ahash_aead_aes192_fb = crypto_alloc_ahash(((b"hmac(sha1)\0".as_ptr()) as *const u8), (0 as u32), (0 as u32));
            if __kforge_is_err((((*(ctx)).ahash_aead_aes192_fb) as *const core::ffi::c_void)) {
                (*(ctx)).ahash_aead_aes192_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_ahash);
                crypto_free_sync_skcipher((*(ctx)).cipher_aes192_fb);
                (*(ctx)).cipher_aes192_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_sync_skcipher);
            }
        }
    }
    (*(ctx)).auth_alg = (((2 as i32)) as u32);
    return (0 as i32);
}

// source line 1068
unsafe extern "C" fn _qcrypto_cra_aead_aes_sha256_init(mut tfm: *mut crypto_aead) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_aead_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (((&raw mut (qcrypto_dev))) as *mut crypto_priv);
    crypto_aead_set_reqsize(tfm, (((456u64)) as u32));
    rc = _qcrypto_aead_cra_init(tfm);
    if (rc) != 0 {
        return rc;
    }
    (*(ctx)).cipher_aes192_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_sync_skcipher);
    (*(ctx)).ahash_aead_aes192_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_ahash);
    if (!(((*(cp)).ce_support).aes_key_192)) {
        (*(ctx)).cipher_aes192_fb = crypto_alloc_sync_skcipher(((b"cbc(aes)\0".as_ptr()) as *const u8), (0 as u32), (0 as u32));
        if __kforge_is_err((((*(ctx)).cipher_aes192_fb) as *const core::ffi::c_void)) {
            (*(ctx)).cipher_aes192_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_sync_skcipher);
        } else {
            (*(ctx)).ahash_aead_aes192_fb = crypto_alloc_ahash(((b"hmac(sha256)\0".as_ptr()) as *const u8), (0 as u32), (0 as u32));
            if __kforge_is_err((((*(ctx)).ahash_aead_aes192_fb) as *const core::ffi::c_void)) {
                (*(ctx)).ahash_aead_aes192_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_ahash);
                crypto_free_sync_skcipher((*(ctx)).cipher_aes192_fb);
                (*(ctx)).cipher_aes192_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_sync_skcipher);
            }
        }
    }
    (*(ctx)).auth_alg = (((3 as i32)) as u32);
    return (0 as i32);
}

// source line 1100
unsafe extern "C" fn _qcrypto_skcipher_exit(mut tfm: *mut crypto_skcipher) {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    if (!((list_empty((((((&raw mut (*(ctx)).rsp_queue)) as *mut list_head)) as *const list_head))) != 0)) {
        { {
}
_printk(((b"\x013_qcrypto__cra_skcipher_exit: requests still outstanding\n\0".as_ptr()) as *const u8)) };
    }
}

// source line 1108
unsafe extern "C" fn _qcrypto_aes_skcipher_exit(mut tfm: *mut crypto_skcipher) {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    _qcrypto_skcipher_exit(tfm);
    if !((*(ctx)).cipher_aes192_fb).is_null() {
        crypto_free_sync_skcipher((*(ctx)).cipher_aes192_fb);
    }
    (*(ctx)).cipher_aes192_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_sync_skcipher);
}

// source line 1118
unsafe extern "C" fn _qcrypto_cra_aead_exit(mut tfm: *mut crypto_aead) {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_aead_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    if (!((list_empty((((((&raw mut (*(ctx)).rsp_queue)) as *mut list_head)) as *const list_head))) != 0)) {
        { {
}
_printk(((b"\x013_qcrypto__cra_aead_exit: requests still outstanding\n\0".as_ptr()) as *const u8)) };
    }
}

// source line 1126
unsafe extern "C" fn _qcrypto_cra_aead_aes_exit(mut tfm: *mut crypto_aead) {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_aead_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    if (!((list_empty((((((&raw mut (*(ctx)).rsp_queue)) as *mut list_head)) as *const list_head))) != 0)) {
        { {
}
_printk(((b"\x013_qcrypto__cra_aead_exit: requests still outstanding\n\0".as_ptr()) as *const u8)) };
    }
    if !((*(ctx)).cipher_aes192_fb).is_null() {
        crypto_free_sync_skcipher((*(ctx)).cipher_aes192_fb);
    }
    if !((*(ctx)).ahash_aead_aes192_fb).is_null() {
        crypto_free_ahash((*(ctx)).ahash_aead_aes192_fb);
    }
    (*(ctx)).cipher_aes192_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_sync_skcipher);
    (*(ctx)).ahash_aead_aes192_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_ahash);
}

// source line 1140
unsafe extern "C" fn _disp_stats(mut id: i32) -> i32 {
    let mut pstat: *mut crypto_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_stat);
    let mut len: i32 = (0 as i32);
    let mut flags: u64 = 0 as u64;
    let mut cp: *mut crypto_priv = (((&raw mut (qcrypto_dev))) as *mut crypto_priv);
    let mut pe: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut i: i32 = 0 as i32;
    pstat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    len = scnprintf((((&raw mut (_debug_read_buf))) as *mut u8), (((4095 as i32)) as u64), ((b"\nQTI crypto accelerator %d Statistics\n\0".as_ptr()) as *const u8), ((id).wrapping_add((1 as i32))));
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   SK CIPHER AES encryption          : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).sk_cipher_aes_enc)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   SK CIPHER AES decryption          : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).sk_cipher_aes_dec)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   SK CIPHER DES encryption          : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).sk_cipher_des_enc)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   SK CIPHER DES decryption          : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).sk_cipher_des_dec)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   SK CIPHER 3DES encryption         : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).sk_cipher_3des_enc)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   SK CIPHER 3DES decryption         : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).sk_cipher_3des_dec)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   SK CIPHER operation success       : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).sk_cipher_op_success)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   SK CIPHER operation fail          : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).sk_cipher_op_fail)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD SHA1-AES encryption            : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_sha1_aes_enc)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD SHA1-AES decryption            : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_sha1_aes_dec)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD SHA1-DES encryption            : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_sha1_des_enc)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD SHA1-DES decryption            : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_sha1_des_dec)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD SHA1-3DES encryption           : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_sha1_3des_enc)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD SHA1-3DES decryption           : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_sha1_3des_dec)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD SHA256-AES encryption          : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_sha256_aes_enc)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD SHA256-AES decryption          : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_sha256_aes_dec)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD SHA256-DES encryption          : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_sha256_des_enc)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD SHA256-DES decryption          : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_sha256_des_dec)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD SHA256-3DES encryption         : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_sha256_3des_enc)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD SHA256-3DES decryption         : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_sha256_3des_dec)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD CCM-AES encryption             : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_ccm_aes_enc)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD CCM-AES decryption             : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_ccm_aes_dec)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD RFC4309-CCM-AES encryption     : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_rfc4309_ccm_aes_enc)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD RFC4309-CCM-AES decryption     : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_rfc4309_ccm_aes_dec)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD operation success              : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_op_success)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD operation fail                 : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_op_fail)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AEAD bad message                    : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).aead_bad_msg)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AHASH SHA1 digest                   : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).sha1_digest)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AHASH SHA256 digest                 : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).sha256_digest)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AHASH SHA1 HMAC digest              : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).sha1_hmac_digest)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AHASH SHA256 HMAC digest            : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).sha256_hmac_digest)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AHASH operation success             : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).ahash_op_success)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   AHASH operation fail                : %llu\n\0".as_ptr()) as *const u8), (*(pstat)).ahash_op_fail)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   resp start, resp stop, max rsp queue reorder-cnt : %u %u %u %u\n\0".as_ptr()) as *const u8), (*(cp)).resp_start, (*(cp)).resp_stop, (*(cp)).max_resp_qlen, (*(cp)).max_reorder_cnt)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   max queue length, no avail          : %u %u\n\0".as_ptr()) as *const u8), (*(cp)).max_qlen, (*(cp)).no_avail)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   work queue                          : %u %u %u\n\0".as_ptr()) as *const u8), (*(cp)).queue_work_eng3, (*(cp)).queue_work_not_eng3, (*(cp)).queue_work_not_eng3_nz)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        pe = { {
}
((((((((*((((&raw mut (*(cp)).engine_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut crypto_engine = { {
}
(((((((((*(pe)).elist).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) }; pe = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(pe)).elist)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cp)).engine_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   Engine %4d Req max %d          : %llu\n\0".as_ptr()) as *const u8), (*(pe)).unit, (*(pe)).max_req_used, (*(pe)).total_req)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"   Engine %4d Req Error               : %llu\n\0".as_ptr()) as *const u8), (*(pe)).unit, (*(pe)).err_req)); len = __nv; __nv };
            qce_get_driver_stats((*(pe)).qce);
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_2; }
            if ((*((((&raw mut (*(cp)).cpu_req)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (_debug_read_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((4096 as i32)).wrapping_sub(len))).wrapping_sub((1 as i32)))) as u64), ((b"CPU %d Issue Req                     : %d\n\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(cp)).cpu_req)) as *mut u32)).wrapping_offset((i) as isize)))); len = __nv; __nv };
            }
        }
    }
    return len;
}

// source line 1314
unsafe extern "C" fn _qcrypto_remove_engine(mut pengine: *mut crypto_engine) {
    let mut cp: *mut crypto_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_priv);
    let mut q_alg: *mut qcrypto_alg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_alg);
    let mut n: *mut qcrypto_alg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_alg);
    let mut flags: u64 = 0 as u64;
    let mut pe: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    cp = (*(pengine)).pcp;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_del((((&raw mut (*(pengine)).elist)) as *mut list_head));
    if (*(pengine)).first_engine {
        (*(cp)).first_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
        pe = { {
}
((((((((*((((&raw mut (*(cp)).engine_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) };
        if !(pe).is_null() {
            (*(pe)).first_engine = ((1 as i32)) != 0;
            (*(cp)).first_engine = pe;
        }
    }
    if (((*(cp)).next_engine) == (pengine)) {
        (*(cp)).next_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    }
    if (((*(cp)).scheduled_eng) == (pengine)) {
        (*(cp)).scheduled_eng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    }
    spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
    { let __lp = ((&raw mut (*(cp)).total_units)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    cancel_work_sync((((&raw mut (*(pengine)).bw_reaper_ws)) as *mut work_struct));
    cancel_work_sync((((&raw mut (*(pengine)).bw_allocate_ws)) as *mut work_struct));
    timer_delete_sync((((&raw mut (*(pengine)).bw_reaper_timer)) as *mut timer_list));
    if !((*(pengine)).icc_path).is_null() {
        icc_put((*(pengine)).icc_path);
    }
    (*(pengine)).icc_path = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icc_path);
    kfree_sensitive((((*(pengine)).preq_pool) as *const core::ffi::c_void));
    if ((*(cp)).total_units) != 0 {
        return;
    }
    {
        { { let __v: *mut qcrypto_alg = { {
}
((((((((*((((&raw mut (*(cp)).alg_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcrypto_alg) }; q_alg = __v; __v }; { let __v: *mut qcrypto_alg = { {
}
(((((((((*(q_alg)).entry).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcrypto_alg) }; n = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut qcrypto_alg = n; q_alg = __v; __v }; { let __v: *mut qcrypto_alg = { {
}
(((((((((*(n)).entry).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcrypto_alg) }; n = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(q_alg)).entry)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cp)).alg_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(q_alg)).alg_type) == ((0 as u32))) {
                crypto_unregister_skcipher((((&raw mut (*(q_alg)).cipher_alg)) as *mut skcipher_alg));
            }
            if (((*(q_alg)).alg_type) == ((((1 as i32)) as u32))) {
                crypto_unregister_ahash((((&raw mut (*(q_alg)).sha_alg)) as *mut ahash_alg));
            }
            if (((*(q_alg)).alg_type) == ((((2 as i32)) as u32))) {
                crypto_unregister_aead((((&raw mut (*(q_alg)).aead_alg)) as *mut aead_alg));
            }
            list_del((((&raw mut (*(q_alg)).entry)) as *mut list_head));
            kfree_sensitive(((q_alg) as *const core::ffi::c_void));
        }
    }
}

// source line 1368
unsafe extern "C" fn _qcrypto_remove(mut pdev: *mut platform_device) {
    let mut pengine: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut cp: *mut crypto_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_priv);
    pengine = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut crypto_engine);
    if (!(!(pengine).is_null())) {
        return;
    }
    cp = (*(pengine)).pcp;
    mutex_lock((((&raw mut (*(cp)).engine_lock)) as *mut mutex));
    _qcrypto_remove_engine(pengine);
    mutex_unlock((((&raw mut (*(cp)).engine_lock)) as *mut mutex));
    if !((*(pengine)).qce).is_null() {
        qce_close((*(pengine)).qce);
    }
    kfree_sensitive(((pengine) as *const core::ffi::c_void));
}

// source line 1386
unsafe extern "C" fn _qcrypto_check_aes_keylen(mut cp: *mut crypto_priv, mut len: u32) -> i32 {
    match ((len) as i128) {
        16 | 32 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            if ((*(cp)).ce_support).aes_key_192 {
                break '__kf_sw_1;
            } else {
                return ((22 as i32)).wrapping_neg();
            }
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 1405
unsafe extern "C" fn _qcrypto_setkey_aes_192_fallback(mut tfm: *mut crypto_skcipher, mut key: *const u8) -> i32 {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut ret: i32 = 0 as i32;
    (*(ctx)).enc_key_len = (((24 as i32)) as u32);
    crypto_sync_skcipher_clear_flags((*(ctx)).cipher_aes192_fb, (((1048320 as i32)) as u32));
    crypto_sync_skcipher_set_flags((*(ctx)).cipher_aes192_fb, ((crypto_skcipher_get_flags(tfm)) & ((((1048320 as i32)) as u32))));
    ret = crypto_sync_skcipher_setkey((*(ctx)).cipher_aes192_fb, key, (((24 as i32)) as u32));
    return ret;
}

// source line 1432
unsafe extern "C" fn _qcrypto_setkey_aes(mut tfm: *mut crypto_skcipher, mut key: *const u8, mut keylen: u32) -> i32 {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    if (((((*(ctx)).flags) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
        return (0 as i32);
    }
    if ((((((keylen) == ((((24 as i32)) as u32)))) && ((!(((*(cp)).ce_support).aes_key_192))))) && (!((*(ctx)).cipher_aes192_fb).is_null())) {
        return _qcrypto_setkey_aes_192_fallback(tfm, key);
    }
    if (_qcrypto_check_aes_keylen(cp, keylen)) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    (*(ctx)).enc_key_len = keylen;
    if (!(((((*(ctx)).flags) & ((((2 as i32)) as u32)))) != 0)) {
        if ((key) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
            memcpy((((((&raw mut (*(ctx)).enc_key)) as *mut u8)) as *mut core::ffi::c_void), ((key) as *const core::ffi::c_void), ((keylen) as u64));
        } else {
            { {
}
_printk(((b"\x013%s Invalid key pointer\n\0".as_ptr()) as *const u8), ((b"_qcrypto_setkey_aes\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 1460
unsafe extern "C" fn _qcrypto_setkey_aes_xts(mut tfm: *mut crypto_skcipher, mut key: *const u8, mut keylen: u32) -> i32 {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    if (((((*(ctx)).flags) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
        return (0 as i32);
    }
    if (_qcrypto_check_aes_keylen(cp, { let __a: u32 = keylen; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    (*(ctx)).enc_key_len = keylen;
    if (!(((((*(ctx)).flags) & ((((2 as i32)) as u32)))) != 0)) {
        if ((key) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
            memcpy((((((&raw mut (*(ctx)).enc_key)) as *mut u8)) as *mut core::ffi::c_void), ((key) as *const core::ffi::c_void), ((keylen) as u64));
        } else {
            { {
}
_printk(((b"\x013%s Invalid key pointer\n\0".as_ptr()) as *const u8), ((b"_qcrypto_setkey_aes_xts\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 1483
unsafe extern "C" fn _qcrypto_setkey_des(mut tfm: *mut crypto_skcipher, mut key: *const u8, mut keylen: u32) -> i32 {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut dctx: des_ctx = core::mem::zeroed::<des_ctx>();
    if (!(!(key).is_null())) {
        { {
}
_printk(((b"\x013%s Invalid key pointer\n\0".as_ptr()) as *const u8), ((b"_qcrypto_setkey_des\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(ctx)).flags) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
        { {
}
_printk(((b"\x013%s HW KEY usage not supported for DES algorithm\n\0".as_ptr()) as *const u8), ((b"_qcrypto_setkey_des\0".as_ptr()) as *const u8)) };
        return (0 as i32);
    }
    if ((keylen) != ((((8 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (dctx))) as *mut des_ctx)) as *mut core::ffi::c_void), (0 as i32), (128u64));
    (*(ctx)).enc_key_len = keylen;
    if (!(((((*(ctx)).flags) & ((((2 as i32)) as u32)))) != 0)) {
        memcpy((((((&raw mut (*(ctx)).enc_key)) as *mut u8)) as *mut core::ffi::c_void), ((key) as *const core::ffi::c_void), ((keylen) as u64));
    }
    return (0 as i32);
}

// source line 1528
unsafe extern "C" fn _qcrypto_setkey_3des(mut tfm: *mut crypto_skcipher, mut key: *const u8, mut keylen: u32) -> i32 {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    if (((((*(ctx)).flags) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
        { {
}
_printk(((b"\x013%s HW KEY usage not supported for 3DES algorithm\n\0".as_ptr()) as *const u8), ((b"_qcrypto_setkey_3des\0".as_ptr()) as *const u8)) };
        return (0 as i32);
    }
    if ((keylen) != ((((24 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(ctx)).enc_key_len = keylen;
    if (!(((((*(ctx)).flags) & ((((2 as i32)) as u32)))) != 0)) {
        if ((key) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
            memcpy((((((&raw mut (*(ctx)).enc_key)) as *mut u8)) as *mut core::ffi::c_void), ((key) as *const core::ffi::c_void), ((keylen) as u64));
        } else {
            { {
}
_printk(((b"\x013%s Invalid key pointer\n\0".as_ptr()) as *const u8), ((b"_qcrypto_setkey_3des\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 1553
unsafe extern "C" fn seq_response(mut work: *mut work_struct) {
    let mut cp: *mut crypto_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_priv);
    let mut list: *mut llist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llist_node);
    let mut rev: *mut llist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llist_node);
    let mut pengine: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut flags: u64 = 0 as u64;
    let mut total_unit: i32 = 0 as i32;
    let mut t: *mut llist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llist_node);
    let mut arsp: *mut qcrypto_resp_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_resp_ctx);
    let mut areq: *mut crypto_async_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_async_request);
    let mut __ai_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret: u32 = 0 as u32;
    let mut __ai_ptr__1: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret__2: u32 = 0 as u32;
    let mut __ai_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret__4: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                cp = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_priv) };
                rev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llist_node);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: again
            1 => {
                list = llist_del_all((((&raw mut (*(cp)).ordered_resp_list)) as *mut llist_head));
                if (!(!(list).is_null())) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                '__kf_loop_1: while !(list).is_null() {
                    t = list;
                    list = llist_next(list);
                    (*(t)).next = rev;
                    rev = t;
                }
                '__kf_loop_2: while !(rev).is_null() {
                    arsp = { {
}
(((((((rev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcrypto_resp_ctx) };
                    rev = llist_next(rev);
                    areq = (*(arsp)).async_req;
                    local_bh_disable();
                    (((*(areq)).complete).unwrap_unchecked())(((areq) as *mut core::ffi::c_void), (*(arsp)).res);
                    local_bh_enable();
                    atomic_dec((((&raw mut (*(cp)).resp_cnt)) as *mut atomic_t));
                }
                if ((((atomic_read((((((&raw mut (*(cp)).resp_cnt)) as *mut atomic_t)) as *const atomic_t))) < ((200 as i32)))) && ((({ let mut __ai_ptr: *mut u32 = (((&raw mut (*(cp)).ce_req_proc_sts)) as *mut u32);
{
}
instrument_atomic_read_write(((__ai_ptr) as *const core::ffi::c_void), (4u64));
{ let mut __ret: u32 = ((__cmpxchg_mb(((__ai_ptr) as *mut core::ffi::c_void), (0 as u64), (((1 as i32)) as u64), (((4u64)) as i32))) as u32);
__ret } }) == ((0 as u32))))) {
                    { let __lp = ((&raw mut (*(cp)).resp_start)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    {
                        total_unit = (*(cp)).total_units;
                        '__kf_loop_3: while (({ let __old = total_unit; let __nv = (__old).wrapping_sub(1); total_unit = __nv; __old }) > ((0 as i32))) {
                            {
                                {
                                    (1 as i32);
                                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
                                }
                                {
                                }
                                {
                                }
                            }
                            pengine = _avail_eng(cp);
                            spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
                            if !(pengine).is_null() {
                                _start_qcrypto_process(cp, pengine);
                            } else {
                                break '__kf_loop_3;
                            }
                        }
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: end
            2 => {
                if (({ let mut __ai_ptr__1: *mut u32 = (((&raw mut (*(cp)).sched_resp_workq_status)) as *mut u32);
{
}
instrument_atomic_read_write(((__ai_ptr__1) as *const core::ffi::c_void), (4u64));
{ let mut __ret__2: u32 = ((__cmpxchg_mb(((__ai_ptr__1) as *mut core::ffi::c_void), (((2 as i32)) as u64), (((1 as i32)) as u64), (((4u64)) as i32))) as u32);
__ret__2 } }) == ((((2 as i32)) as u32))) {
                    __kforge_lbl = 1; continue '__kforge_sm;
                } else {
                    if (({ let mut __ai_ptr__3: *mut u32 = (((&raw mut (*(cp)).sched_resp_workq_status)) as *mut u32);
{
}
instrument_atomic_read_write(((__ai_ptr__3) as *const core::ffi::c_void), (4u64));
{ let mut __ret__4: u32 = ((__cmpxchg_mb(((__ai_ptr__3) as *mut core::ffi::c_void), (((1 as i32)) as u64), (0 as u64), (((4u64)) as i32))) as u32);
__ret__4 } }) == ((((2 as i32)) as u32))) {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1616
unsafe extern "C" fn _qcrypto_tfm_complete(mut pengine: *mut crypto_engine, mut r#type: u32, mut tfm_ctx: *mut core::ffi::c_void, mut cur_arsp: *mut qcrypto_resp_ctx, mut res: i32) {
    let mut cp: *mut crypto_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_priv);
    let mut flags: u64 = 0 as u64;
    let mut arsp: *mut qcrypto_resp_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_resp_ctx);
    let mut plist: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut resp_qlen: u32 = 0 as u32;
    let mut cnt: u32 = 0 as u32;
    let mut __ai_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret: u32 = 0 as u32;
    let mut cpu: u32 = 0 as u32;
    let mut __ai_ptr__1: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret__2: u32 = 0 as u32;
    let mut __ai_ptr__3: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret__4: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                cp = (*(pengine)).pcp;
                cnt = (0 as u32);
                match ((r#type) as i128) {
                    15 => '__kf_sw_1: {
                        plist = (((&raw mut (*(((tfm_ctx) as *mut qcrypto_sha_ctx))).rsp_queue)) as *mut list_head);
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        plist = (((&raw mut (*(((tfm_ctx) as *mut qcrypto_cipher_ctx))).rsp_queue)) as *mut list_head);
                        break '__kf_sw_1;
                    },
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                (*(cur_arsp)).res = res;
                '__kf_loop_2: while (!((list_empty(((plist) as *const list_head))) != 0)) {
                    arsp = { {
}
((((((((*(plist)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qcrypto_resp_ctx) };
                    if (((*(arsp)).res) == (((115 as i32)).wrapping_neg())) {
                        break '__kf_loop_2;
                    }
                    list_del((((&raw mut (*(arsp)).list)) as *mut list_head));
                    llist_add((((&raw mut (*(arsp)).llist)) as *mut llist_node), (((&raw mut (*(cp)).ordered_resp_list)) as *mut llist_head));
                    atomic_inc((((&raw mut (*(cp)).resp_cnt)) as *mut atomic_t));
                    { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
                }
                resp_qlen = ((atomic_read((((((&raw mut (*(cp)).resp_cnt)) as *mut atomic_t)) as *const atomic_t))) as u32);
                if ((resp_qlen) > ((*(cp)).max_resp_qlen)) {
                    (*(cp)).max_resp_qlen = resp_qlen;
                }
                if ((cnt) > ((*(cp)).max_reorder_cnt)) {
                    (*(cp)).max_reorder_cnt = cnt;
                }
                if ((((resp_qlen) >= ((((400 as i32)) as u32)))) && ((({ let mut __ai_ptr: *mut u32 = (((&raw mut (*(cp)).ce_req_proc_sts)) as *mut u32);
{
}
instrument_atomic_read_write(((__ai_ptr) as *const core::ffi::c_void), (4u64));
{ let mut __ret: u32 = ((__cmpxchg_mb(((__ai_ptr) as *mut core::ffi::c_void), (((1 as i32)) as u64), (0 as u64), (((4u64)) as i32))) as u32);
__ret } }) == ((((1 as i32)) as u32))))) {
                    { let __lp = ((&raw mut (*(cp)).resp_stop)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
                spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                if (!(llist_empty((((((&raw mut (*(cp)).ordered_resp_list)) as *mut llist_head)) as *const llist_head)))) {
                    if (*(pengine)).first_engine {
                        cpu = (((32 as i32)) as u32);
                        { let __lp = ((&raw mut (*(cp)).queue_work_eng3)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    } else {
                        { let __lp = ((&raw mut (*(cp)).queue_work_not_eng3)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        cpu = (((*(cp)).cpu_getting_irqs_frm_first_ce) as u32);
                        if ((!((*(cp)).first_engine).is_null()) && ((atomic_read((((((&raw mut (*((*(cp)).first_engine)).req_count)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                            if ((resp_qlen) < ((((64 as i32)) as u32))) {
                                return;
                            }
                            { let __lp = ((&raw mut (*(cp)).queue_work_not_eng3_nz)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        }
                    }
                    if (({ let mut __ai_ptr__1: *mut u32 = (((&raw mut (*(cp)).sched_resp_workq_status)) as *mut u32);
{
}
instrument_atomic_read_write(((__ai_ptr__1) as *const core::ffi::c_void), (4u64));
{ let mut __ret__2: u32 = ((__cmpxchg_mb(((__ai_ptr__1) as *mut core::ffi::c_void), (0 as u64), (((1 as i32)) as u64), (((4u64)) as i32))) as u32);
__ret__2 } }) == ((0 as u32))) {
                        queue_work_on(((cpu) as i32), (*(cp)).resp_wq, (((&raw mut (*(cp)).resp_work)) as *mut work_struct));
                    } else {
                        if (({ let mut __ai_ptr__3: *mut u32 = (((&raw mut (*(cp)).sched_resp_workq_status)) as *mut u32);
{
}
instrument_atomic_read_write(((__ai_ptr__3) as *const core::ffi::c_void), (4u64));
{ let mut __ret__4: u32 = ((__cmpxchg_mb(((__ai_ptr__3) as *mut core::ffi::c_void), (((1 as i32)) as u64), (((2 as i32)) as u64), (((4u64)) as i32))) as u32);
__ret__4 } }) == ((0 as u32))) {
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                    }
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1699
unsafe extern "C" fn req_done(mut pqcrypto_req_control: *mut qcrypto_req_control) {
    let mut pengine: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut areq: *mut crypto_async_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_async_request);
    let mut cp: *mut crypto_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_priv);
    let mut arsp: *mut qcrypto_resp_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_resp_ctx);
    let mut r#type: u32 = (0 as u32);
    let mut tfm_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cpu: u32 = 0 as u32;
    let mut res: i32 = 0 as i32;
    pengine = (*(pqcrypto_req_control)).pce;
    cp = (*(pengine)).pcp;
    areq = (*(pqcrypto_req_control)).req;
    arsp = (*(pqcrypto_req_control)).arsp;
    res = (*(pqcrypto_req_control)).res;
    qcrypto_free_req_control(pengine, pqcrypto_req_control);
    if !(areq).is_null() {
        r#type = crypto_tfm_alg_type((*(areq)).tfm);
        tfm_ctx = crypto_tfm_ctx((*(areq)).tfm);
    }
    cpu = (*(((get_current()) as *mut thread_info))).cpu;
    (*(pengine)).irq_cpu = cpu;
    if (*(pengine)).first_engine {
        if ((cpu) != ((((*(cp)).cpu_getting_irqs_frm_first_ce) as u32))) {
            (*(cp)).cpu_getting_irqs_frm_first_ce = ((cpu) as i32);
        }
    }
    if !(areq).is_null() {
        _qcrypto_tfm_complete(pengine, r#type, tfm_ctx, arsp, res);
    }
    if (({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(cp)).ce_req_proc_sts)) as *mut u32)) as *const u32)) as *const u32) }) == ((((1 as i32)) as u32))) {
        _start_qcrypto_process(cp, pengine);
    }
}

// source line 1733
unsafe extern "C" fn _qce_ahash_complete(mut cookie: *mut core::ffi::c_void, mut digest: *mut u8, mut authdata: *mut u8, mut ret: i32) {
    let mut areq: *mut ahash_request = ((cookie) as *mut ahash_request);
    let mut async_req: *mut crypto_async_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_async_request);
    let mut ahash: *mut crypto_ahash = crypto_ahash_reqtfm(areq);
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(areq)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(areq)) as *mut qcrypto_sha_req_ctx);
    let mut cp: *mut crypto_priv = (*(sha_ctx)).cp;
    let mut pstat: *mut crypto_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_stat);
    let mut diglen: u32 = crypto_ahash_digestsize(ahash);
    let mut auth32: *mut u32 = ((authdata) as *mut u32);
    let mut pengine: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut pqcrypto_req_control: *mut qcrypto_req_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_req_control);
    async_req = (((&raw mut (*(areq)).base)) as *mut crypto_async_request);
    pstat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    pengine = (*(rctx)).pengine;
    pqcrypto_req_control = find_req_control_for_areq(pengine, async_req);
    if ((pqcrypto_req_control) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_req_control))) {
        { {
}
_printk(((b"\x013async request not found\n\0".as_ptr()) as *const u8)) };
        return;
    }
    if !(digest).is_null() {
        memcpy((((((&raw mut (*(rctx)).digest)) as *mut u8)) as *mut core::ffi::c_void), ((digest) as *const core::ffi::c_void), ((diglen) as u64));
        if ((*(rctx)).last_blk) != 0 {
            memcpy((((*(areq)).result) as *mut core::ffi::c_void), ((digest) as *const core::ffi::c_void), ((diglen) as u64));
        }
    }
    if !(authdata).is_null() {
        (*((((&raw mut (*(rctx)).byte_count)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(auth32).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (*(rctx)).byte_count)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*(auth32).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (*(rctx)).byte_count)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*(auth32).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (*(rctx)).byte_count)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*(auth32).wrapping_offset(((3 as i32)) as isize));
    }
    (*(areq)).src = (*(rctx)).src;
    (*(areq)).nbytes = (*(rctx)).nbytes;
    (*(rctx)).last_blk = (0 as u8);
    (*(rctx)).first_blk = (0 as u8);
    if (ret) != 0 {
        (*(pqcrypto_req_control)).res = ((6 as i32)).wrapping_neg();
        { let __lp = ((&raw mut (*(pstat)).ahash_op_fail)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        (*(pqcrypto_req_control)).res = (0 as i32);
        { let __lp = ((&raw mut (*(pstat)).ahash_op_success)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if ((*(cp)).ce_support).aligned_only {
        (*(areq)).src = (*(rctx)).orig_src;
        kfree((((*(rctx)).data) as *const core::ffi::c_void));
    }
    req_done(pqcrypto_req_control);
}

// source line 1794
unsafe extern "C" fn _qce_sk_cipher_complete(mut cookie: *mut core::ffi::c_void, mut icb: *mut u8, mut iv: *mut u8, mut ret: i32) {
    let mut areq: *mut skcipher_request = ((cookie) as *mut skcipher_request);
    let mut async_req: *mut crypto_async_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_async_request);
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(areq);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_stat);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut pengine: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut pqcrypto_req_control: *mut qcrypto_req_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_req_control);
    async_req = (((&raw mut (*(areq)).base)) as *mut crypto_async_request);
    pstat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    rctx = ((skcipher_request_ctx(areq)) as *mut qcrypto_cipher_req_ctx);
    pengine = (*(rctx)).pengine;
    pqcrypto_req_control = find_req_control_for_areq(pengine, async_req);
    if ((pqcrypto_req_control) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_req_control))) {
        { {
}
_printk(((b"\x013async request not found\n\0".as_ptr()) as *const u8)) };
        return;
    }
    if !(iv).is_null() {
        memcpy((((((&raw mut (*(ctx)).iv)) as *mut u8)) as *mut core::ffi::c_void), ((iv) as *const core::ffi::c_void), ((crypto_skcipher_ivsize(tfm)) as u64));
    }
    if (ret) != 0 {
        (*(pqcrypto_req_control)).res = ((6 as i32)).wrapping_neg();
        { let __lp = ((&raw mut (*(pstat)).sk_cipher_op_fail)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        (*(pqcrypto_req_control)).res = (0 as i32);
        { let __lp = ((&raw mut (*(pstat)).sk_cipher_op_success)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if ((*(cp)).ce_support).aligned_only {
        let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
        let mut num_sg: u32 = (0 as u32);
        let mut bytes: u32 = (0 as u32);
        rctx = ((skcipher_request_ctx(areq)) as *mut qcrypto_cipher_req_ctx);
        (*(areq)).src = (*(rctx)).orig_src;
        (*(areq)).dst = (*(rctx)).orig_dst;
        num_sg = ((qcrypto_count_sg((*(areq)).dst, (((*(areq)).cryptlen) as i32))) as u32);
        bytes = ((qcrypto_sg_copy_from_buffer((*(areq)).dst, num_sg, (((*(rctx)).data) as *mut core::ffi::c_void), (((*(areq)).cryptlen) as u64))) as u32);
        if ((bytes) != ((*(areq)).cryptlen)) {
            { {
}
_printk(((b"\x014bytes copied=0x%x bytes to copy= 0x%x\n\0".as_ptr()) as *const u8), bytes, (*(areq)).cryptlen) };
        }
        kfree_sensitive((((*(rctx)).data) as *const core::ffi::c_void));
    }
    req_done(pqcrypto_req_control);
}

// source line 1853
unsafe extern "C" fn _qce_aead_complete(mut cookie: *mut core::ffi::c_void, mut icv: *mut u8, mut iv: *mut u8, mut ret: i32) {
    let mut areq: *mut aead_request = ((cookie) as *mut aead_request);
    let mut async_req: *mut crypto_async_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_async_request);
    let mut aead: *mut crypto_aead = crypto_aead_reqtfm(areq);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(((*(areq)).base).tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut pstat: *mut crypto_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_stat);
    let mut pengine: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut pqcrypto_req_control: *mut qcrypto_req_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_req_control);
    async_req = (((&raw mut (*(areq)).base)) as *mut crypto_async_request);
    pstat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    rctx = ((aead_request_ctx(areq)) as *mut qcrypto_cipher_req_ctx);
    pengine = (*(rctx)).pengine;
    pqcrypto_req_control = find_req_control_for_areq(pengine, async_req);
    if ((pqcrypto_req_control) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_req_control))) {
        { {
}
_printk(((b"\x013async request not found\n\0".as_ptr()) as *const u8)) };
        return;
    }
    if (((*(rctx)).mode) == ((((4 as i32)) as u32))) {
        kfree_sensitive((((*(rctx)).adata) as *const core::ffi::c_void));
    } else {
        let mut ivsize: u32 = crypto_aead_ivsize(aead);
        if ((ret) == ((0 as i32))) {
            if (((*(rctx)).dir) == ((0 as u32))) {
                scatterwalk_map_and_copy(((icv) as *mut core::ffi::c_void), (*(areq)).dst, (((*(areq)).cryptlen).wrapping_add((*(areq)).assoclen)), (*(ctx)).authsize, (1 as i32));
            } else {
                let mut tmp: [u8; 32] = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
                scatterwalk_map_and_copy((((((&raw mut (tmp))) as *mut u8)) as *mut core::ffi::c_void), (*(areq)).src, (((((*(areq)).assoclen).wrapping_add((*(areq)).cryptlen))).wrapping_sub((*(ctx)).authsize)), (*(ctx)).authsize, (0 as i32));
                ret = memcmp(((icv) as *const core::ffi::c_void), (((((&raw mut (tmp))) as *mut u8)) as *const core::ffi::c_void), (((*(ctx)).authsize) as u64));
                if ((ret) != ((0 as i32))) {
                    ret = ((74 as i32)).wrapping_neg();
                }
            }
        } else {
            ret = ((6 as i32)).wrapping_neg();
        }
        if !(iv).is_null() {
            memcpy((((((&raw mut (*(ctx)).iv)) as *mut u8)) as *mut core::ffi::c_void), ((iv) as *const core::ffi::c_void), ((ivsize) as u64));
        }
    }
    if ((ret) == (((74 as i32)).wrapping_neg())) {
        { let __lp = ((&raw mut (*(pstat)).aead_bad_msg)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        if (ret) != 0 {
            { let __lp = ((&raw mut (*(pstat)).aead_op_fail)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            { let __lp = ((&raw mut (*(pstat)).aead_op_success)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    (*(pqcrypto_req_control)).res = ret;
    req_done(pqcrypto_req_control);
}

// source line 1920
unsafe extern "C" fn aead_ccm_set_msg_len(mut block: *mut u8, mut msglen: u32, mut csize: i32) -> i32 {
    let mut data: u32 = 0 as u32;
    memset(((block) as *mut core::ffi::c_void), (0 as i32), ((csize) as u64));
    { let __old = block; let __nv = __old.wrapping_offset((csize) as isize); block = __nv; __nv };
    if ((csize) >= ((4 as i32))) {
        csize = (4 as i32);
    } else {
        if ((msglen) > ((((((1 as i32)) << (((((8 as i32)).wrapping_mul(csize))) as u32))) as u32))) {
            return ((75 as i32)).wrapping_neg();
        }
    }
    data = __fswab32(msglen);
    memcpy((((block).wrapping_offset(((csize) as isize).wrapping_neg())) as *mut core::ffi::c_void), (((((((((&raw mut (data))) as *mut u32)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)).wrapping_offset(((csize) as isize).wrapping_neg())) as *const core::ffi::c_void), ((csize) as u64));
    return (0 as i32);
}

// source line 1938
unsafe extern "C" fn qccrypto_set_aead_ccm_nonce(mut qreq: *mut qce_req, mut assoclen: u32) -> i32 {
    let mut i: u32 = (((((*((*(qreq)).iv).wrapping_offset(((0 as i32)) as isize))) as u32)).wrapping_add((((1 as i32)) as u32)));
    memcpy((((((((((&raw mut (*(qreq)).nonce)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((*(qreq)).iv) as *const core::ffi::c_void), (((*(qreq)).ivsize) as u64));
    { let __lp = ((((((&raw mut (*(qreq)).nonce)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((((8 as i32)) as u32)).wrapping_mul({ let __a: u32 = (((*(qreq)).authsize).wrapping_sub((((2 as i32)) as u32))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u8))); *__lp = __nv; __nv };
    if (assoclen) != 0 {
        { let __lp = ((((((&raw mut (*(qreq)).nonce)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u8))); *__lp = __nv; __nv };
    }
    if ((i) > ((((16 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    return aead_ccm_set_msg_len((((((&raw mut (*(qreq)).nonce)) as *mut u8)).wrapping_offset(((16 as i32)) as isize)).wrapping_offset(((i) as isize).wrapping_neg()), (*(qreq)).cryptlen, ((i) as i32));
}

// source line 1957
unsafe extern "C" fn qcrypto_aead_ccm_format_adata(mut qreq: *mut qce_req, mut alen: u32, mut sg: *mut scatterlist, mut adata: *mut u8) -> i32 {
    let mut len: u32 = 0 as u32;
    let mut bytes: u32 = (0 as u32);
    let mut num_sg: u32 = (0 as u32);
    if ((alen) < ((((65280 as i32)) as u32))) {
        (*(((adata) as *mut u16))) = ((((__fswab16(((alen) as u16))) as i32)) as u16);
        len = (((2 as i32)) as u32);
    } else {
        if ((((alen) >= ((((65280 as i32)) as u32)))) && (((alen) <= ((4294967295 as u32))))) {
            (*(((adata) as *mut u16))) = (((((((65279 as i32)) as u16)) as i32)) as u16);
            (*(((((((adata).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *mut u32))) = __fswab32(alen);
            len = (((6 as i32)) as u32);
        } else {
            (*(((adata) as *mut u16))) = (((((((65535 as i32)) as u16)) as i32)) as u16);
            (*(((((((adata).wrapping_offset(((6 as i32)) as isize))) as *mut u8)) as *mut u32))) = __fswab32(alen);
            len = (((10 as i32)) as u32);
        }
    }
    { let __old = adata; let __nv = __old.wrapping_offset((len) as isize); adata = __nv; __nv };
    (*(qreq)).assoclen = ((((((alen).wrapping_add(len))).wrapping_add((15 as u32)))) & ((!((15 as u32)))));
    num_sg = ((qcrypto_count_sg(sg, ((alen) as i32))) as u32);
    bytes = ((qcrypto_sg_copy_to_buffer(sg, num_sg, ((adata) as *mut core::ffi::c_void), ((alen) as u64))) as u32);
    if ((bytes) != (alen)) {
        { {
}
_printk(((b"\x014bytes copied=0x%x bytes to copy= 0x%x\n\0".as_ptr()) as *const u8), bytes, alen) };
    }
    return (0 as i32);
}

// source line 1993
unsafe extern "C" fn _qcrypto_process_skcipher(mut pengine: *mut crypto_engine, mut pqcrypto_req_control: *mut qcrypto_req_control) -> i32 {
    let mut async_req: *mut crypto_async_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_async_request);
    let mut qreq: qce_req = core::mem::zeroed::<qce_req>();
    let mut ret: i32 = 0 as i32;
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cipher_ctx: *mut qcrypto_cipher_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_ctx);
    let mut req: *mut skcipher_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skcipher_request);
    let mut tfm: *mut crypto_skcipher = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_skcipher);
    async_req = (*(pqcrypto_req_control)).req;
    req = { {
}
(((((((async_req) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut skcipher_request) };
    cipher_ctx = ((crypto_tfm_ctx((*(async_req)).tfm)) as *mut qcrypto_cipher_ctx);
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).pengine = pengine;
    tfm = crypto_skcipher_reqtfm(req);
    if ((*((*(pengine)).pcp)).ce_support).aligned_only {
        let mut bytes: u32 = (0 as u32);
        let mut num_sg: u32 = (0 as u32);
        (*(rctx)).orig_src = (*(req)).src;
        (*(rctx)).orig_dst = (*(req)).dst;
        (*(rctx)).data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((((*(req)).cryptlen).wrapping_add((((64 as i32)) as u32)))) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((((*(req)).cryptlen).wrapping_add((((64 as i32)) as u32)))) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (((*(rctx)).data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            return ((12 as i32)).wrapping_neg();
        }
        num_sg = ((qcrypto_count_sg((*(req)).src, (((*(req)).cryptlen) as i32))) as u32);
        bytes = ((qcrypto_sg_copy_to_buffer((*(req)).src, num_sg, (((*(rctx)).data) as *mut core::ffi::c_void), (((*(req)).cryptlen) as u64))) as u32);
        if ((bytes) != ((*(req)).cryptlen)) {
            { {
}
_printk(((b"\x014bytes copied=0x%x bytes to copy= 0x%x\n\0".as_ptr()) as *const u8), bytes, (*(req)).cryptlen) };
        }
        sg_set_buf((((&raw mut (*(rctx)).dsg)) as *mut scatterlist), (((*(rctx)).data) as *const core::ffi::c_void), (*(req)).cryptlen);
        sg_mark_end((((&raw mut (*(rctx)).dsg)) as *mut scatterlist));
        (*(rctx)).iv = (*(req)).iv;
        (*(req)).src = (((&raw mut (*(rctx)).dsg)) as *mut scatterlist);
        (*(req)).dst = (((&raw mut (*(rctx)).dsg)) as *mut scatterlist);
    }
    (qreq).op = (0 as u32);
    (qreq).qce_cb = Some(_qce_sk_cipher_complete);
    (qreq).areq = ((req) as *mut core::ffi::c_void);
    (qreq).alg = (*(rctx)).alg;
    (qreq).dir = (*(rctx)).dir;
    (qreq).mode = (*(rctx)).mode;
    (qreq).enckey = (((&raw mut (*(cipher_ctx)).enc_key)) as *mut u8);
    (qreq).encklen = (*(cipher_ctx)).enc_key_len;
    (qreq).iv = (*(req)).iv;
    (qreq).ivsize = crypto_skcipher_ivsize(tfm);
    (qreq).cryptlen = (*(req)).cryptlen;
    (qreq).use_pmem = (0 as u32);
    (qreq).flags = (*(cipher_ctx)).flags;
    if (((((*(cipher_ctx)).enc_key_len) == ((0 as u32)))) && (((((*((*(pengine)).pcp)).platform_support).hw_key_support) == ((0 as u32))))) {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        ret = qce_ablk_cipher_req((*(pengine)).qce, (((&raw mut (qreq))) as *mut qce_req));
    }
    return ret;
}

// source line 2055
unsafe extern "C" fn _qcrypto_process_ahash(mut pengine: *mut crypto_engine, mut pqcrypto_req_control: *mut qcrypto_req_control) -> i32 {
    let mut async_req: *mut crypto_async_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_async_request);
    let mut req: *mut ahash_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request);
    let mut sreq: qce_sha_req = core::mem::zeroed::<qce_sha_req>();
    let mut rctx: *mut qcrypto_sha_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_sha_req_ctx);
    let mut sha_ctx: *mut qcrypto_sha_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_sha_ctx);
    let mut ret: i32 = (0 as i32);
    async_req = (*(pqcrypto_req_control)).req;
    req = { {
}
(((((((async_req) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ahash_request) };
    rctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    sha_ctx = ((crypto_tfm_ctx((*(async_req)).tfm)) as *mut qcrypto_sha_ctx);
    (*(rctx)).pengine = pengine;
    (sreq).qce_cb = Some(_qce_ahash_complete);
    (sreq).digest = (((((((&raw mut (*(rctx)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    (sreq).src = (*(req)).src;
    (*((((&raw mut (sreq).auth_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(rctx)).byte_count)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (sreq).auth_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(rctx)).byte_count)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    (*((((&raw mut (sreq).auth_data)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut (*(rctx)).byte_count)) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
    (*((((&raw mut (sreq).auth_data)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut (*(rctx)).byte_count)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
    (sreq).first_blk = ((*(rctx)).first_blk) != 0;
    (sreq).last_blk = ((*(rctx)).last_blk) != 0;
    (sreq).size = (*(req)).nbytes;
    (sreq).areq = ((req) as *mut core::ffi::c_void);
    (sreq).flags = (*(sha_ctx)).flags;
    match (((*(sha_ctx)).alg) as i128) {
        0 => '__kf_sw_1: {
            (sreq).alg = (0 as u32);
            (sreq).authkey = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (sreq).alg = (((1 as i32)) as u32);
            (sreq).authkey = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (sreq).alg = (((2 as i32)) as u32);
            (sreq).authkey = (((((((&raw mut (*(sha_ctx)).authkey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
            (sreq).authklen = (((64 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (sreq).alg = (((3 as i32)) as u32);
            (sreq).authkey = (((((((&raw mut (*(sha_ctx)).authkey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
            (sreq).authklen = (((64 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013Algorithm %d not supported, exiting\n\0".as_ptr()) as *const u8), (*(sha_ctx)).alg) };
            ret = ((1 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    ret = qce_process_sha_req((*(pengine)).qce, (((&raw mut (sreq))) as *mut qce_sha_req));
    return ret;
}

// source line 2114
unsafe extern "C" fn _qcrypto_process_aead(mut pengine: *mut crypto_engine, mut pqcrypto_req_control: *mut qcrypto_req_control) -> i32 {
    let mut async_req: *mut crypto_async_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_async_request);
    let mut qreq: qce_req = core::mem::zeroed::<qce_req>();
    let mut ret: i32 = (0 as i32);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cipher_ctx: *mut qcrypto_cipher_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_ctx);
    let mut req: *mut aead_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aead_request);
    let mut aead: *mut crypto_aead = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_aead);
    async_req = (*(pqcrypto_req_control)).req;
    req = { {
}
(((((((async_req) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aead_request) };
    aead = crypto_aead_reqtfm(req);
    rctx = ((aead_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).pengine = pengine;
    cipher_ctx = ((crypto_tfm_ctx((*(async_req)).tfm)) as *mut qcrypto_cipher_ctx);
    (qreq).op = (((2 as i32)) as u32);
    (qreq).qce_cb = Some(_qce_aead_complete);
    (qreq).areq = ((req) as *mut core::ffi::c_void);
    (qreq).alg = (*(rctx)).alg;
    (qreq).dir = (*(rctx)).dir;
    (qreq).mode = (*(rctx)).mode;
    (qreq).iv = (*(rctx)).iv;
    (qreq).enckey = (((&raw mut (*(cipher_ctx)).enc_key)) as *mut u8);
    (qreq).encklen = (*(cipher_ctx)).enc_key_len;
    (qreq).authkey = (((&raw mut (*(cipher_ctx)).auth_key)) as *mut u8);
    (qreq).authklen = (*(cipher_ctx)).auth_key_len;
    (qreq).authsize = crypto_aead_authsize(aead);
    (qreq).auth_alg = (*(cipher_ctx)).auth_alg;
    if (((qreq).mode) == ((((4 as i32)) as u32))) {
        (qreq).ivsize = (((16 as i32)) as u32);
    } else {
        (qreq).ivsize = crypto_aead_ivsize(aead);
    }
    (qreq).flags = (*(cipher_ctx)).flags;
    if (((qreq).mode) == ((((4 as i32)) as u32))) {
        let mut assoclen: u32 = 0 as u32;
        if (((qreq).dir) == ((0 as u32))) {
            (qreq).cryptlen = (*(req)).cryptlen;
        } else {
            (qreq).cryptlen = (((*(req)).cryptlen).wrapping_sub((qreq).authsize));
        }
        assoclen = (*(req)).assoclen;
        if ((*(rctx)).ccmtype) != 0 {
            { let __old = assoclen; let __nv = __old.wrapping_sub((((8 as i32)) as u32)); assoclen = __nv; __nv };
        }
        ret = qccrypto_set_aead_ccm_nonce((((&raw mut (qreq))) as *mut qce_req), assoclen);
        if (ret) != 0 {
            return ret;
        }
        if (assoclen) != 0 {
            (*(rctx)).adata = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((((assoclen).wrapping_add((((100 as i32)) as u32)))) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((((assoclen).wrapping_add((((100 as i32)) as u32)))) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (!(!((*(rctx)).adata).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            ret = qcrypto_aead_ccm_format_adata((((&raw mut (qreq))) as *mut qce_req), assoclen, (*(req)).src, (*(rctx)).adata);
        } else {
            (qreq).assoclen = (0 as u32);
            (*(rctx)).adata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        if (ret) != 0 {
            kfree_sensitive((((*(rctx)).adata) as *const core::ffi::c_void));
            return ret;
        }
        (qreq).asg = (((&raw mut (*(rctx)).asg)) as *mut scatterlist);
        if !((*(rctx)).adata).is_null() {
            sg_set_buf((qreq).asg, (((*(rctx)).adata) as *const core::ffi::c_void), (qreq).assoclen);
        }
        sg_mark_end((qreq).asg);
    }
    ret = qce_aead_req((*(pengine)).qce, (((&raw mut (qreq))) as *mut qce_req));
    return ret;
}

// source line 2205
unsafe extern "C" fn _qcrypto_static_assign_engine(mut cp: *mut crypto_priv) -> *mut crypto_engine {
    let mut pengine: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if !((*(cp)).next_engine).is_null() {
        pengine = (*(cp)).next_engine;
    } else {
        pengine = { {
}
((((((((*((((&raw mut (*(cp)).engine_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) };
    }
    if (list_is_last((((((&raw mut (*(pengine)).elist)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cp)).engine_list)) as *mut list_head)) as *const list_head))) != 0 {
        (*(cp)).next_engine = { {
}
((((((((*((((&raw mut (*(cp)).engine_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) };
    } else {
        (*(cp)).next_engine = { {
}
(((((((((*(pengine)).elist).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) };
    }
    spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
    return pengine;
}

// source line 2227
unsafe extern "C" fn _start_qcrypto_process(mut cp: *mut crypto_priv, mut pengine: *mut crypto_engine) -> i32 {
    let mut async_req: *mut crypto_async_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_async_request);
    let mut backlog_eng: *mut crypto_async_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_async_request);
    let mut backlog_cp: *mut crypto_async_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_async_request);
    let mut flags: u64 = 0 as u64;
    let mut r#type: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut pstat: *mut crypto_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_stat);
    let mut tfm_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cipher_rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut ahash_rctx: *mut qcrypto_sha_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_sha_req_ctx);
    let mut skcipher_req: *mut skcipher_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skcipher_request);
    let mut ahash_req: *mut ahash_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request);
    let mut aead_req: *mut aead_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aead_request);
    let mut arsp: *mut qcrypto_resp_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_resp_ctx);
    let mut pqcrypto_req_control: *mut qcrypto_req_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_req_control);
    let mut cpu: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                async_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_async_request);
                backlog_eng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_async_request);
                backlog_cp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_async_request);
                ret = (0 as i32);
                cpu = (((8 as i32)) as u32);
                if (({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(cp)).ce_req_proc_sts)) as *mut u32)) as *const u32)) as *const u32) }) == ((0 as u32))) {
                    return (0 as i32);
                }
                if (((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0 {
                    cpu = (*(((get_current()) as *mut thread_info))).cpu;
                    if ((cpu) >= ((((8 as i32)) as u32))) {
                        cpu = (((7 as i32)) as u32);
                    }
                } else {
                    cpu = (((8 as i32)) as u32);
                }
                pstat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: again
            1 => {
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                if ((((((*(pengine)).issue_req) as i32)) != 0) || (((((atomic_read((((((&raw mut (*(pengine)).req_count)) as *mut atomic_t)) as *const atomic_t))) as u32)) >= ((*(pengine)).max_req)))) {
                    spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
                    return (0 as i32);
                }
                backlog_eng = crypto_get_backlog((((&raw mut (*(pengine)).req_queue)) as *mut crypto_queue));
                if (((*(pengine)).bw_state) != ((((1 as i32)) as u32))) {
                    spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
                    return (0 as i32);
                }
                async_req = crypto_dequeue_request((((&raw mut (*(pengine)).req_queue)) as *mut crypto_queue));
                if (!(!(async_req).is_null())) {
                    backlog_cp = crypto_get_backlog((((&raw mut (*(cp)).req_queue)) as *mut crypto_queue));
                    async_req = crypto_dequeue_request((((&raw mut (*(cp)).req_queue)) as *mut crypto_queue));
                    if (!(!(async_req).is_null())) {
                        spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
                        return (0 as i32);
                    }
                }
                pqcrypto_req_control = qcrypto_alloc_req_control(pengine);
                if ((pqcrypto_req_control) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_req_control))) {
                    { {
}
_printk(((b"\x013Allocation of request failed\n\0".as_ptr()) as *const u8)) };
                    spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
                    return (0 as i32);
                }
                r#type = crypto_tfm_alg_type((*(async_req)).tfm);
                tfm_ctx = crypto_tfm_ctx((*(async_req)).tfm);
                match ((r#type) as i128) {
                    15 => '__kf_sw_1: {
                        ahash_req = { {
}
(((((((async_req) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ahash_request) };
                        ahash_rctx = ((ahash_request_ctx(ahash_req)) as *mut qcrypto_sha_req_ctx);
                        arsp = (((&raw mut (*(ahash_rctx)).rsp_entry)) as *mut qcrypto_resp_ctx);
                        list_add_tail((((&raw mut (*(arsp)).list)) as *mut list_head), (((&raw mut (*(((tfm_ctx) as *mut qcrypto_sha_ctx))).rsp_queue)) as *mut list_head));
                        break '__kf_sw_1;
                    },
                    5 => '__kf_sw_1: {
                        skcipher_req = { {
}
(((((((async_req) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut skcipher_request) };
                        cipher_rctx = ((skcipher_request_ctx(skcipher_req)) as *mut qcrypto_cipher_req_ctx);
                        arsp = (((&raw mut (*(cipher_rctx)).rsp_entry)) as *mut qcrypto_resp_ctx);
                        list_add_tail((((&raw mut (*(arsp)).list)) as *mut list_head), (((&raw mut (*(((tfm_ctx) as *mut qcrypto_cipher_ctx))).rsp_queue)) as *mut list_head));
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        aead_req = { {
}
(((((((async_req) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aead_request) };
                        cipher_rctx = ((aead_request_ctx(aead_req)) as *mut qcrypto_cipher_req_ctx);
                        arsp = (((&raw mut (*(cipher_rctx)).rsp_entry)) as *mut qcrypto_resp_ctx);
                        list_add_tail((((&raw mut (*(arsp)).list)) as *mut list_head), (((&raw mut (*(((tfm_ctx) as *mut qcrypto_cipher_ctx))).rsp_queue)) as *mut list_head));
                        break '__kf_sw_1;
                    },
                }
                (*(arsp)).res = ((115 as i32)).wrapping_neg();
                (*(arsp)).async_req = async_req;
                (*(pqcrypto_req_control)).pce = pengine;
                (*(pqcrypto_req_control)).req = async_req;
                (*(pqcrypto_req_control)).arsp = arsp;
                { let __lp = ((&raw mut (*(pengine)).active_seq)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(pengine)).check_flag = ((1 as i32)) != 0;
                (*(pengine)).issue_req = ((1 as i32)) != 0;
                { let __lp = ((((((&raw mut (*(cp)).cpu_req)) as *mut u32)).wrapping_offset((cpu) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                {
                    {
                    }
                    core::arch::asm!("dmb ish", options(nostack));
                }
                spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
                if !(backlog_eng).is_null() {
                    (((*(backlog_eng)).complete).unwrap_unchecked())(((backlog_eng) as *mut core::ffi::c_void), ((115 as i32)).wrapping_neg());
                }
                if !(backlog_cp).is_null() {
                    (((*(backlog_cp)).complete).unwrap_unchecked())(((backlog_cp) as *mut core::ffi::c_void), ((115 as i32)).wrapping_neg());
                }
                match ((r#type) as i128) {
                    5 => '__kf_sw_2: {
                        ret = _qcrypto_process_skcipher(pengine, pqcrypto_req_control);
                        break '__kf_sw_2;
                    },
                    15 => '__kf_sw_2: {
                        ret = _qcrypto_process_ahash(pengine, pqcrypto_req_control);
                        break '__kf_sw_2;
                    },
                    3 => '__kf_sw_2: {
                        ret = _qcrypto_process_aead(pengine, pqcrypto_req_control);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        ret = ((22 as i32)).wrapping_neg();
                    },
                }
                (*(pengine)).issue_req = ((0 as i32)) != 0;
                {
                    {
                    }
                    core::arch::asm!("dmb ish", options(nostack));
                }
                { let __lp = ((&raw mut (*(pengine)).total_req)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if (ret) != 0 {
                    { let __lp = ((&raw mut (*(pengine)).err_req)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    qcrypto_free_req_control(pengine, pqcrypto_req_control);
                    if ((r#type) == ((((5 as i32)) as u32))) {
                        { let __lp = ((&raw mut (*(pstat)).sk_cipher_op_fail)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    } else {
                        if ((r#type) == ((((15 as i32)) as u32))) {
                            { let __lp = ((&raw mut (*(pstat)).ahash_op_fail)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        } else {
                            { let __lp = ((&raw mut (*(pstat)).aead_op_fail)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        }
                    }
                    _qcrypto_tfm_complete(pengine, r#type, tfm_ctx, arsp, ret);
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 2386
#[inline(always)]
unsafe extern "C" fn _next_eng(mut cp: *mut crypto_priv, mut p: *mut crypto_engine) -> *mut crypto_engine {
    if ((((p) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine)))) || ((list_is_last((((((&raw mut (*(p)).elist)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cp)).engine_list)) as *mut list_head)) as *const list_head))) != 0)) {
        p = { {
}
((((((((*((((&raw mut (*(cp)).engine_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) };
    } else {
        p = { {
}
(((((((((*(p)).elist).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) };
    }
    return p;
}

// source line 2397
unsafe extern "C" fn _avail_eng(mut cp: *mut crypto_priv) -> *mut crypto_engine {
    let mut q: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut p: *mut crypto_engine = (*(cp)).scheduled_eng;
    let mut q1: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut eng_cnt: i32 = (*(cp)).total_units;
    if core::hint::unlikely((list_empty((((((&raw mut (*(cp)).engine_list)) as *mut list_head)) as *const list_head))) != 0) {
        { {
}
_printk(((b"\x013%s: no valid ce to schedule\n\0".as_ptr()) as *const u8), ((b"_avail_eng\0".as_ptr()) as *const u8)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    }
    p = _next_eng(cp, p);
    q1 = p;
    '__kf_loop_1: while (({ let __old = eng_cnt; let __nv = (__old).wrapping_sub(1); eng_cnt = __nv; __old }) > ((0 as i32))) {
        if (((!((*(p)).issue_req))) && (((((atomic_read((((((&raw mut (*(p)).req_count)) as *mut atomic_t)) as *const atomic_t))) as u32)) < ((*(p)).max_req)))) {
            q = p;
            break '__kf_loop_1;
        }
        p = _next_eng(cp, p);
        if ((q1) == (p)) {
            break '__kf_loop_1;
        }
    }
    (*(cp)).scheduled_eng = q;
    return q;
}

// source line 2425
unsafe extern "C" fn _qcrypto_queue_req(mut cp: *mut crypto_priv, mut pengine: *mut crypto_engine, mut req: *mut crypto_async_request) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if !(pengine).is_null() {
        ret = crypto_enqueue_request((((&raw mut (*(pengine)).req_queue)) as *mut crypto_queue), req);
    } else {
        ret = crypto_enqueue_request((((&raw mut (*(cp)).req_queue)) as *mut crypto_queue), req);
        pengine = _avail_eng(cp);
        if ((((*(cp)).req_queue).qlen) > ((*(cp)).max_qlen)) {
            (*(cp)).max_qlen = ((*(cp)).req_queue).qlen;
        }
    }
    if !(pengine).is_null() {
        match (((*(pengine)).bw_state) as i128) {
            0 => '__kf_sw_1: {
                if (!((*(pengine)).high_bw_req)) {
                    qcrypto_ce_bw_allocate_req(pengine);
                    (*(pengine)).high_bw_req = ((1 as i32)) != 0;
                }
                pengine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                (*(pengine)).high_bw_req = ((1 as i32)) != 0;
                pengine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                pengine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                pengine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
                break '__kf_sw_1;
            },
        }
    } else {
        { let __lp = ((&raw mut (*(cp)).no_avail)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
    if ((!(pengine).is_null()) && ((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(cp)).ce_req_proc_sts)) as *mut u32)) as *const u32)) as *const u32) }) == ((((1 as i32)) as u32))))) {
        _start_qcrypto_process(cp, pengine);
    }
    return ret;
}

// source line 2475
unsafe extern "C" fn _qcrypto_enc_aes_192_fallback(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut err: i32 = 0 as i32;
    let mut __subreq_desc: [u8; 464] = core::mem::zeroed::<[u8; 464]>();
    let mut subreq: *mut skcipher_request = (({ { let __lp = ((&raw mut ((*((((((&raw mut (__subreq_desc))) as *mut u8)) as *mut skcipher_request))).base).tfm)) as *mut *mut crypto_tfm; let __v: *mut crypto_tfm = crypto_sync_skcipher_tfm((*(ctx)).cipher_aes192_fb); *__lp = __v; __v }; (((((&raw mut (__subreq_desc))) as *mut u8)) as *mut core::ffi::c_void) }) as *mut skcipher_request);
    skcipher_request_set_sync_tfm(subreq, (*(ctx)).cipher_aes192_fb);
    skcipher_request_set_callback(subreq, ((*(req)).base).flags, (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    skcipher_request_set_crypt(subreq, (*(req)).src, (*(req)).dst, (*(req)).cryptlen, (((*(req)).iv) as *mut core::ffi::c_void));
    err = crypto_skcipher_encrypt(subreq);
    skcipher_request_zero(subreq);
    return err;
}

// source line 2492
unsafe extern "C" fn _qcrypto_dec_aes_192_fallback(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut err: i32 = 0 as i32;
    let mut __subreq_desc: [u8; 464] = core::mem::zeroed::<[u8; 464]>();
    let mut subreq: *mut skcipher_request = (({ { let __lp = ((&raw mut ((*((((((&raw mut (__subreq_desc))) as *mut u8)) as *mut skcipher_request))).base).tfm)) as *mut *mut crypto_tfm; let __v: *mut crypto_tfm = crypto_sync_skcipher_tfm((*(ctx)).cipher_aes192_fb); *__lp = __v; __v }; (((((&raw mut (__subreq_desc))) as *mut u8)) as *mut core::ffi::c_void) }) as *mut skcipher_request);
    skcipher_request_set_sync_tfm(subreq, (*(ctx)).cipher_aes192_fb);
    skcipher_request_set_callback(subreq, ((*(req)).base).flags, (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    skcipher_request_set_crypt(subreq, (*(req)).src, (*(req)).dst, (*(req)).cryptlen, (((*(req)).iv) as *mut core::ffi::c_void));
    err = crypto_skcipher_decrypt(subreq);
    skcipher_request_zero(subreq);
    return err;
}

// source line 2510
unsafe extern "C" fn _qcrypto_enc_aes_ecb(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let mut __ret_warn_on: i32 = (((!((!(((crypto_tfm_alg_type((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) != ((((5 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qcrypto_msm_dlkm_qcrypto_1();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if (((((((*(ctx)).enc_key_len) == ((((24 as i32)) as u32)))) && ((!(((*(cp)).ce_support).aes_key_192))))) && (!((*(ctx)).cipher_aes192_fb).is_null())) {
        return _qcrypto_enc_aes_192_fallback(req);
    }
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (0 as i32);
    (*(rctx)).alg = (((2 as i32)) as u32);
    (*(rctx)).dir = (0 as u32);
    (*(rctx)).mode = (((1 as i32)) as u32);
    { let __lp = ((&raw mut (*(pstat)).sk_cipher_aes_enc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2538
unsafe extern "C" fn _qcrypto_enc_aes_cbc(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let mut __ret_warn_on: i32 = (((!((!(((crypto_tfm_alg_type((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) != ((((5 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qcrypto_msm_dlkm_qcrypto_2();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if (((((((*(ctx)).enc_key_len) == ((((24 as i32)) as u32)))) && ((!(((*(cp)).ce_support).aes_key_192))))) && (!((*(ctx)).cipher_aes192_fb).is_null())) {
        return _qcrypto_enc_aes_192_fallback(req);
    }
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (0 as i32);
    (*(rctx)).alg = (((2 as i32)) as u32);
    (*(rctx)).dir = (0 as u32);
    (*(rctx)).mode = (0 as u32);
    { let __lp = ((&raw mut (*(pstat)).sk_cipher_aes_enc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2566
unsafe extern "C" fn _qcrypto_enc_aes_ctr(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let mut __ret_warn_on: i32 = (((!((!(((crypto_tfm_alg_type((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) != ((((5 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qcrypto_msm_dlkm_qcrypto_3();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if (((((((*(ctx)).enc_key_len) == ((((24 as i32)) as u32)))) && ((!(((*(cp)).ce_support).aes_key_192))))) && (!((*(ctx)).cipher_aes192_fb).is_null())) {
        return _qcrypto_enc_aes_192_fallback(req);
    }
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (0 as i32);
    (*(rctx)).alg = (((2 as i32)) as u32);
    (*(rctx)).dir = (0 as u32);
    (*(rctx)).mode = (((2 as i32)) as u32);
    { let __lp = ((&raw mut (*(pstat)).sk_cipher_aes_enc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2594
unsafe extern "C" fn _qcrypto_enc_aes_xts(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    { let mut __ret_warn_on: i32 = (((!((!(((crypto_tfm_alg_type((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) != ((((5 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qcrypto_msm_dlkm_qcrypto_4();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (0 as i32);
    (*(rctx)).alg = (((2 as i32)) as u32);
    (*(rctx)).dir = (0 as u32);
    (*(rctx)).mode = (((3 as i32)) as u32);
    { let __lp = ((&raw mut (*(pstat)).sk_cipher_aes_enc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2613
unsafe extern "C" fn _qcrypto_aead_encrypt_aes_ccm(mut req: *mut aead_request) -> i32 {
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_stat);
    if (((((((*(ctx)).authsize) > ((((16 as i32)) as u32)))) || ((((*(ctx)).authsize) < ((((4 as i32)) as u32)))))) || (((((*(ctx)).authsize) & ((((1 as i32)) as u32)))) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(ctx)).auth_key_len) != ((((16 as i32)) as u32)))) && ((((*(ctx)).auth_key_len) != ((((32 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    pstat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    rctx = ((aead_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (1 as i32);
    (*(rctx)).alg = (((2 as i32)) as u32);
    (*(rctx)).dir = (0 as u32);
    (*(rctx)).mode = (((4 as i32)) as u32);
    (*(rctx)).iv = (*(req)).iv;
    (*(rctx)).ccmtype = (0 as i32);
    { let __lp = ((&raw mut (*(pstat)).aead_ccm_aes_enc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2640
unsafe extern "C" fn _qcrypto_aead_rfc4309_enc_aes_ccm(mut req: *mut aead_request) -> i32 {
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    if (((((*(req)).assoclen) != ((((16 as i32)) as u32)))) && ((((*(req)).assoclen) != ((((20 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    rctx = ((aead_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (1 as i32);
    (*(rctx)).alg = (((2 as i32)) as u32);
    (*(rctx)).dir = (0 as u32);
    (*(rctx)).mode = (((4 as i32)) as u32);
    memset((((((&raw mut (*(rctx)).rfc4309_iv)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (*((((&raw mut (*(rctx)).rfc4309_iv)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((3 as i32)) as u8);
    memcpy((((((((((&raw mut (*(rctx)).rfc4309_iv)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(ctx)).ccm4309_nonce)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u64));
    memcpy((((((((((&raw mut (*(rctx)).rfc4309_iv)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((*(req)).iv) as *const core::ffi::c_void), (((8 as i32)) as u64));
    (*(rctx)).ccmtype = (1 as i32);
    (*(rctx)).iv = (((&raw mut (*(rctx)).rfc4309_iv)) as *mut u8);
    { let __lp = ((&raw mut (*(pstat)).aead_rfc4309_ccm_aes_enc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2666
unsafe extern "C" fn _qcrypto_enc_des_ecb(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let mut __ret_warn_on: i32 = (((!((!(((crypto_tfm_alg_type((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) != ((((5 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qcrypto_msm_dlkm_qcrypto_5();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (0 as i32);
    (*(rctx)).alg = (0 as u32);
    (*(rctx)).dir = (0 as u32);
    (*(rctx)).mode = (((1 as i32)) as u32);
    { let __lp = ((&raw mut (*(pstat)).sk_cipher_des_enc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2685
unsafe extern "C" fn _qcrypto_enc_des_cbc(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let mut __ret_warn_on: i32 = (((!((!(((crypto_tfm_alg_type((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) != ((((5 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qcrypto_msm_dlkm_qcrypto_6();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (0 as i32);
    (*(rctx)).alg = (0 as u32);
    (*(rctx)).dir = (0 as u32);
    (*(rctx)).mode = (0 as u32);
    { let __lp = ((&raw mut (*(pstat)).sk_cipher_des_enc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2704
unsafe extern "C" fn _qcrypto_enc_3des_ecb(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let mut __ret_warn_on: i32 = (((!((!(((crypto_tfm_alg_type((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) != ((((5 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qcrypto_msm_dlkm_qcrypto_7();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (0 as i32);
    (*(rctx)).alg = (((1 as i32)) as u32);
    (*(rctx)).dir = (0 as u32);
    (*(rctx)).mode = (((1 as i32)) as u32);
    { let __lp = ((&raw mut (*(pstat)).sk_cipher_3des_enc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2723
unsafe extern "C" fn _qcrypto_enc_3des_cbc(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let mut __ret_warn_on: i32 = (((!((!(((crypto_tfm_alg_type((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) != ((((5 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qcrypto_msm_dlkm_qcrypto_8();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (0 as i32);
    (*(rctx)).alg = (((1 as i32)) as u32);
    (*(rctx)).dir = (0 as u32);
    (*(rctx)).mode = (0 as u32);
    { let __lp = ((&raw mut (*(pstat)).sk_cipher_3des_enc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2742
unsafe extern "C" fn _qcrypto_dec_aes_ecb(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let mut __ret_warn_on: i32 = (((!((!(((crypto_tfm_alg_type((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) != ((((5 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qcrypto_msm_dlkm_qcrypto_9();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if (((((((*(ctx)).enc_key_len) == ((((24 as i32)) as u32)))) && ((!(((*(cp)).ce_support).aes_key_192))))) && (!((*(ctx)).cipher_aes192_fb).is_null())) {
        return _qcrypto_dec_aes_192_fallback(req);
    }
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (0 as i32);
    (*(rctx)).alg = (((2 as i32)) as u32);
    (*(rctx)).dir = (((1 as i32)) as u32);
    (*(rctx)).mode = (((1 as i32)) as u32);
    { let __lp = ((&raw mut (*(pstat)).sk_cipher_aes_dec)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2770
unsafe extern "C" fn _qcrypto_dec_aes_cbc(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let mut __ret_warn_on: i32 = (((!((!(((crypto_tfm_alg_type((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) != ((((5 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qcrypto_msm_dlkm_qcrypto_10();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if (((((((*(ctx)).enc_key_len) == ((((24 as i32)) as u32)))) && ((!(((*(cp)).ce_support).aes_key_192))))) && (!((*(ctx)).cipher_aes192_fb).is_null())) {
        return _qcrypto_dec_aes_192_fallback(req);
    }
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (0 as i32);
    (*(rctx)).alg = (((2 as i32)) as u32);
    (*(rctx)).dir = (((1 as i32)) as u32);
    (*(rctx)).mode = (0 as u32);
    { let __lp = ((&raw mut (*(pstat)).sk_cipher_aes_dec)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2798
unsafe extern "C" fn _qcrypto_dec_aes_ctr(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let mut __ret_warn_on: i32 = (((!((!(((crypto_tfm_alg_type((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) != ((((5 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qcrypto_msm_dlkm_qcrypto_11();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if (((((((*(ctx)).enc_key_len) == ((((24 as i32)) as u32)))) && ((!(((*(cp)).ce_support).aes_key_192))))) && (!((*(ctx)).cipher_aes192_fb).is_null())) {
        return _qcrypto_dec_aes_192_fallback(req);
    }
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (0 as i32);
    (*(rctx)).alg = (((2 as i32)) as u32);
    (*(rctx)).mode = (((2 as i32)) as u32);
    (*(rctx)).dir = (0 as u32);
    { let __lp = ((&raw mut (*(pstat)).sk_cipher_aes_dec)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2828
unsafe extern "C" fn _qcrypto_dec_des_ecb(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let mut __ret_warn_on: i32 = (((!((!(((crypto_tfm_alg_type((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) != ((((5 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qcrypto_msm_dlkm_qcrypto_12();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (0 as i32);
    (*(rctx)).alg = (0 as u32);
    (*(rctx)).dir = (((1 as i32)) as u32);
    (*(rctx)).mode = (((1 as i32)) as u32);
    { let __lp = ((&raw mut (*(pstat)).sk_cipher_des_dec)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2847
unsafe extern "C" fn _qcrypto_dec_des_cbc(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let mut __ret_warn_on: i32 = (((!((!(((crypto_tfm_alg_type((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) != ((((5 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qcrypto_msm_dlkm_qcrypto_13();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (0 as i32);
    (*(rctx)).alg = (0 as u32);
    (*(rctx)).dir = (((1 as i32)) as u32);
    (*(rctx)).mode = (0 as u32);
    { let __lp = ((&raw mut (*(pstat)).sk_cipher_des_dec)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2866
unsafe extern "C" fn _qcrypto_dec_3des_ecb(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let mut __ret_warn_on: i32 = (((!((!(((crypto_tfm_alg_type((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) != ((((5 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qcrypto_msm_dlkm_qcrypto_14();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (0 as i32);
    (*(rctx)).alg = (((1 as i32)) as u32);
    (*(rctx)).dir = (((1 as i32)) as u32);
    (*(rctx)).mode = (((1 as i32)) as u32);
    { let __lp = ((&raw mut (*(pstat)).sk_cipher_3des_dec)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2885
unsafe extern "C" fn _qcrypto_dec_3des_cbc(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let mut __ret_warn_on: i32 = (((!((!(((crypto_tfm_alg_type((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) != ((((5 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qcrypto_msm_dlkm_qcrypto_15();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (0 as i32);
    (*(rctx)).alg = (((1 as i32)) as u32);
    (*(rctx)).dir = (((1 as i32)) as u32);
    (*(rctx)).mode = (0 as u32);
    { let __lp = ((&raw mut (*(pstat)).sk_cipher_3des_dec)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2904
unsafe extern "C" fn _qcrypto_dec_aes_xts(mut req: *mut skcipher_request) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let mut __ret_warn_on: i32 = (((!((!(((crypto_tfm_alg_type((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) != ((((5 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_qcrypto_msm_dlkm_qcrypto_16();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    rctx = ((skcipher_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (0 as i32);
    (*(rctx)).alg = (((2 as i32)) as u32);
    (*(rctx)).mode = (((3 as i32)) as u32);
    (*(rctx)).dir = (((1 as i32)) as u32);
    { let __lp = ((&raw mut (*(pstat)).sk_cipher_aes_dec)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2923
unsafe extern "C" fn _qcrypto_aead_decrypt_aes_ccm(mut req: *mut aead_request) -> i32 {
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_stat);
    if (((((((*(ctx)).authsize) > ((((16 as i32)) as u32)))) || ((((*(ctx)).authsize) < ((((4 as i32)) as u32)))))) || (((((*(ctx)).authsize) & ((((1 as i32)) as u32)))) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(ctx)).auth_key_len) != ((((16 as i32)) as u32)))) && ((((*(ctx)).auth_key_len) != ((((32 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    pstat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    rctx = ((aead_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (1 as i32);
    (*(rctx)).alg = (((2 as i32)) as u32);
    (*(rctx)).dir = (((1 as i32)) as u32);
    (*(rctx)).mode = (((4 as i32)) as u32);
    (*(rctx)).iv = (*(req)).iv;
    (*(rctx)).ccmtype = (0 as i32);
    { let __lp = ((&raw mut (*(pstat)).aead_ccm_aes_dec)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2950
unsafe extern "C" fn _qcrypto_aead_rfc4309_dec_aes_ccm(mut req: *mut aead_request) -> i32 {
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    if (((((*(req)).assoclen) != ((((16 as i32)) as u32)))) && ((((*(req)).assoclen) != ((((20 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    rctx = ((aead_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (1 as i32);
    (*(rctx)).alg = (((2 as i32)) as u32);
    (*(rctx)).dir = (((1 as i32)) as u32);
    (*(rctx)).mode = (((4 as i32)) as u32);
    memset((((((&raw mut (*(rctx)).rfc4309_iv)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (*((((&raw mut (*(rctx)).rfc4309_iv)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((3 as i32)) as u8);
    memcpy((((((((((&raw mut (*(rctx)).rfc4309_iv)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(ctx)).ccm4309_nonce)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u64));
    memcpy((((((((((&raw mut (*(rctx)).rfc4309_iv)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((*(req)).iv) as *const core::ffi::c_void), (((8 as i32)) as u64));
    (*(rctx)).ccmtype = (1 as i32);
    (*(rctx)).iv = (((&raw mut (*(rctx)).rfc4309_iv)) as *mut u8);
    { let __lp = ((&raw mut (*(pstat)).aead_rfc4309_ccm_aes_dec)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 2975
unsafe extern "C" fn _qcrypto_aead_setauthsize(mut authenc: *mut crypto_aead, mut authsize: u32) -> i32 {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_aead_ctx(authenc)) as *mut qcrypto_cipher_ctx);
    (*(ctx)).authsize = authsize;
    return (0 as i32);
}

// source line 2984
unsafe extern "C" fn _qcrypto_aead_ccm_setauthsize(mut authenc: *mut crypto_aead, mut authsize: u32) -> i32 {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_aead_ctx(authenc)) as *mut qcrypto_cipher_ctx);
    match ((authsize) as i128) {
        4 | 6 | 8 | 10 | 12 | 14 | 16 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    (*(ctx)).authsize = authsize;
    return (0 as i32);
}

// source line 3005
unsafe extern "C" fn _qcrypto_aead_rfc4309_ccm_setauthsize(mut authenc: *mut crypto_aead, mut authsize: u32) -> i32 {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_aead_ctx(authenc)) as *mut qcrypto_cipher_ctx);
    match ((authsize) as i128) {
        8 | 12 | 16 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    (*(ctx)).authsize = authsize;
    return (0 as i32);
}

// source line 3022
unsafe extern "C" fn _qcrypto_aead_setkey(mut tfm: *mut crypto_aead, mut key: *const u8, mut keylen: u32) -> i32 {
    let mut ctx: *mut qcrypto_cipher_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_ctx);
    let mut rta: *mut rtattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rtattr);
    let mut param: *mut crypto_authenc_key_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_authenc_key_param);
    let mut ret: i32 = 0 as i32;
    '__lbl_badkey: {
        ctx = ((crypto_aead_ctx(tfm)) as *mut qcrypto_cipher_ctx);
        rta = ((key) as *mut rtattr);
        if (!(((((((keylen) >= ((((((4u64)) as i32)) as u32)))) && ((((((*(rta)).rta_len) as u64)) >= ((4u64)))))) && ((((((*(rta)).rta_len) as u32)) <= (keylen)))))) {
            break '__lbl_badkey;
        }
        if (((((*(rta)).rta_type) as i32)) != ((1 as i32))) {
            break '__lbl_badkey;
        }
        if (((((((((*(rta)).rta_len) as i32)) as u64)).wrapping_sub((4 as u64)))) < ((4u64))) {
            break '__lbl_badkey;
        }
        param = (((((((rta) as *mut u8)).wrapping_offset(((4 as u64)) as isize)) as *mut core::ffi::c_void)) as *mut crypto_authenc_key_param);
        (*(ctx)).enc_key_len = __fswab32((*(param)).enckeylen);
        { let __old = key; let __nv = __old.wrapping_offset(((((((((((*(rta)).rta_len) as u32)).wrapping_add((4 as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((!((3 as u32)))))) as isize); key = __nv; __nv };
        { let __old = keylen; let __nv = __old.wrapping_sub((((((((((*(rta)).rta_len) as u32)).wrapping_add((4 as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((!((3 as u32)))))); keylen = __nv; __nv };
        if ((keylen) < ((*(ctx)).enc_key_len)) {
            break '__lbl_badkey;
        }
        (*(ctx)).auth_key_len = ((keylen).wrapping_sub((*(ctx)).enc_key_len));
        if (((((*(ctx)).enc_key_len) >= ((((64 as i32)) as u32)))) || ((((*(ctx)).auth_key_len) >= ((((64 as i32)) as u32))))) {
            break '__lbl_badkey;
        }
        memset((((((&raw mut (*(ctx)).auth_key)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
        memcpy((((((&raw mut (*(ctx)).enc_key)) as *mut u8)) as *mut core::ffi::c_void), (((key).wrapping_offset(((*(ctx)).auth_key_len) as isize)) as *const core::ffi::c_void), (((*(ctx)).enc_key_len) as u64));
        memcpy((((((&raw mut (*(ctx)).auth_key)) as *mut u8)) as *mut core::ffi::c_void), ((key) as *const core::ffi::c_void), (((*(ctx)).auth_key_len) as u64));
        if (((((((*(ctx)).enc_key_len) == ((((24 as i32)) as u32)))) && (!((*(ctx)).cipher_aes192_fb).is_null()))) && (!((*(ctx)).ahash_aead_aes192_fb).is_null())) {
            crypto_ahash_clear_flags((*(ctx)).ahash_aead_aes192_fb, (((!((0 as i32)))) as u32));
            ret = crypto_ahash_setkey((*(ctx)).ahash_aead_aes192_fb, (((((&raw mut (*(ctx)).auth_key)) as *mut u8)) as *const u8), (*(ctx)).auth_key_len);
            if (ret) != 0 {
                break '__lbl_badkey;
            }
            crypto_sync_skcipher_clear_flags((*(ctx)).cipher_aes192_fb, (((!((0 as i32)))) as u32));
            ret = crypto_sync_skcipher_setkey((*(ctx)).cipher_aes192_fb, (((((&raw mut (*(ctx)).enc_key)) as *mut u8)) as *const u8), (*(ctx)).enc_key_len);
            if (ret) != 0 {
                break '__lbl_badkey;
            }
        }
        return (0 as i32);
    } // label: badkey
    (*(ctx)).enc_key_len = (0 as u32);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 3075
unsafe extern "C" fn _qcrypto_aead_ccm_setkey(mut aead: *mut crypto_aead, mut key: *const u8, mut keylen: u32) -> i32 {
    let mut tfm: *mut crypto_tfm = crypto_aead_tfm(aead);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    match ((keylen) as i128) {
        16 | 32 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            if ((*(cp)).ce_support).aes_key_192 {
                break '__kf_sw_1;
            } else {
                (*(ctx)).enc_key_len = (0 as u32);
                return ((22 as i32)).wrapping_neg();
            }
        },
        _ => '__kf_sw_1: {
            (*(ctx)).enc_key_len = (0 as u32);
            return ((22 as i32)).wrapping_neg();
        },
    }
    (*(ctx)).enc_key_len = keylen;
    memcpy((((((&raw mut (*(ctx)).enc_key)) as *mut u8)) as *mut core::ffi::c_void), ((key) as *const core::ffi::c_void), ((keylen) as u64));
    (*(ctx)).auth_key_len = keylen;
    memcpy((((((&raw mut (*(ctx)).auth_key)) as *mut u8)) as *mut core::ffi::c_void), ((key) as *const core::ffi::c_void), ((keylen) as u64));
    return (0 as i32);
}

// source line 3107
unsafe extern "C" fn _qcrypto_aead_rfc4309_ccm_setkey(mut aead: *mut crypto_aead, mut key: *const u8, mut key_len: u32) -> i32 {
    let mut tfm: *mut crypto_tfm = crypto_aead_tfm(aead);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut ret: i32 = 0 as i32;
    if ((key_len) < ((((3 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    { let __old = key_len; let __nv = __old.wrapping_sub((((3 as i32)) as u32)); key_len = __nv; __nv };
    memcpy((((((&raw mut (*(ctx)).ccm4309_nonce)) as *mut u8)) as *mut core::ffi::c_void), (((key).wrapping_offset((key_len) as isize)) as *const core::ffi::c_void), (((3 as i32)) as u64));
    ret = _qcrypto_aead_ccm_setkey(aead, key, key_len);
    return ret;
}

// source line 3122
unsafe extern "C" fn _qcrypto_aead_aes_192_fb_a_cb(mut rctx: *mut qcrypto_cipher_req_ctx, mut res: i32) {
    let mut req: *mut aead_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aead_request);
    let mut areq: *mut crypto_async_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_async_request);
    req = (*(rctx)).aead_req;
    areq = (((&raw mut (*(req)).base)) as *mut crypto_async_request);
    if !((*(rctx)).fb_aes_req).is_null() {
        skcipher_request_free((*(rctx)).fb_aes_req);
    }
    if !((*(rctx)).fb_hash_req).is_null() {
        ahash_request_free((*(rctx)).fb_hash_req);
    }
    (*(rctx)).fb_aes_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skcipher_request);
    (*(rctx)).fb_hash_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request);
    kfree((((*(rctx)).fb_aes_iv) as *const core::ffi::c_void));
    (((*(areq)).complete).unwrap_unchecked())(((areq) as *mut core::ffi::c_void), res);
}

// source line 3141
unsafe extern "C" fn _aead_aes_fb_stage2_ahash_complete(mut data: *mut core::ffi::c_void, mut err: i32) {
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut req: *mut aead_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aead_request);
    let mut ctx: *mut qcrypto_cipher_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_ctx);
    rctx = ((data) as *mut qcrypto_cipher_req_ctx);
    req = (*(rctx)).aead_req;
    ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
    if ((err) == ((0 as i32))) {
        scatterwalk_map_and_copy((((((&raw mut (*(rctx)).fb_ahash_digest)) as *mut u8)) as *mut core::ffi::c_void), (*(rctx)).fb_aes_dst, (*(req)).cryptlen, (*(ctx)).authsize, (1 as i32));
    }
    _qcrypto_aead_aes_192_fb_a_cb(rctx, err);
}

// source line 3167
unsafe extern "C" fn _start_aead_aes_fb_stage2_hmac(mut rctx: *mut qcrypto_cipher_req_ctx) -> i32 {
    let mut ahash_req: *mut ahash_request = (*(rctx)).fb_hash_req;
    ahash_request_set_callback(ahash_req, (((1024 as i32)) as u32), Some(_aead_aes_fb_stage2_ahash_complete), ((rctx) as *mut core::ffi::c_void));
    return crypto_ahash_digest(ahash_req);
}

// source line 3179
unsafe extern "C" fn _aead_aes_fb_stage2_decrypt_complete(mut data: *mut core::ffi::c_void, mut err: i32) {
    let mut rctx: *mut qcrypto_cipher_req_ctx = ((data) as *mut qcrypto_cipher_req_ctx);
    _qcrypto_aead_aes_192_fb_a_cb(rctx, err);
}

// source line 3195
unsafe extern "C" fn _start_aead_aes_fb_stage2_decrypt(mut rctx: *mut qcrypto_cipher_req_ctx) -> i32 {
    let mut aes_req: *mut skcipher_request = (*(rctx)).fb_aes_req;
    skcipher_request_set_callback(aes_req, (((1024 as i32)) as u32), Some(_aead_aes_fb_stage2_decrypt_complete), ((rctx) as *mut core::ffi::c_void));
    return crypto_skcipher_decrypt(aes_req);
}

// source line 3207
unsafe extern "C" fn _aead_aes_fb_stage1_ahash_complete(mut data: *mut core::ffi::c_void, mut err: i32) {
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut req: *mut aead_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aead_request);
    let mut ctx: *mut qcrypto_cipher_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_ctx);
    let mut tmp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_ret: {
        rctx = ((data) as *mut qcrypto_cipher_req_ctx);
        req = (*(rctx)).aead_req;
        ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
        if ((err) == ((0 as i32))) {
            tmp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((*(ctx)).authsize) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((*(ctx)).authsize) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (!(!(tmp).is_null())) {
                err = ((12 as i32)).wrapping_neg();
                break '__lbl_ret;
            }
            scatterwalk_map_and_copy(((tmp) as *mut core::ffi::c_void), (*(rctx)).fb_aes_src, (((*(req)).cryptlen).wrapping_sub((*(ctx)).authsize)), (*(ctx)).authsize, (0 as i32));
            if ((memcmp((((((&raw mut (*(rctx)).fb_ahash_digest)) as *mut u8)) as *const core::ffi::c_void), ((tmp) as *const core::ffi::c_void), (((*(ctx)).authsize) as u64))) != ((0 as i32))) {
                err = ((74 as i32)).wrapping_neg();
            }
            kfree(((tmp) as *const core::ffi::c_void));
        }
    } // label: ret
    if (err) != 0 {
        _qcrypto_aead_aes_192_fb_a_cb(rctx, err);
    } else {
        err = _start_aead_aes_fb_stage2_decrypt(rctx);
        if ((((err) != (((115 as i32)).wrapping_neg()))) && (((err) != (((16 as i32)).wrapping_neg())))) {
            _qcrypto_aead_aes_192_fb_a_cb(rctx, err);
        }
    }
}

// source line 3252
unsafe extern "C" fn _aead_aes_fb_stage1_encrypt_complete(mut data: *mut core::ffi::c_void, mut err: i32) {
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut req: *mut aead_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aead_request);
    let mut ctx: *mut qcrypto_cipher_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_ctx);
    rctx = ((data) as *mut qcrypto_cipher_req_ctx);
    req = (*(rctx)).aead_req;
    ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
    memcpy((((((&raw mut (*(ctx)).iv)) as *mut u8)) as *mut core::ffi::c_void), (((*(rctx)).fb_aes_iv) as *const core::ffi::c_void), (((*(rctx)).ivsize) as u64));
    if (err) != 0 {
        _qcrypto_aead_aes_192_fb_a_cb(rctx, err);
        return;
    }
    err = _start_aead_aes_fb_stage2_hmac(rctx);
    if ((err) == ((0 as i32))) {
        scatterwalk_map_and_copy((((((&raw mut (*(rctx)).fb_ahash_digest)) as *mut u8)) as *mut core::ffi::c_void), (*(rctx)).fb_aes_dst, (*(req)).cryptlen, (*(ctx)).authsize, (1 as i32));
    }
    if ((((err) != (((115 as i32)).wrapping_neg()))) && (((err) != (((16 as i32)).wrapping_neg())))) {
        _qcrypto_aead_aes_192_fb_a_cb(rctx, err);
    }
}

// source line 3290
unsafe extern "C" fn _qcrypto_aead_aes_192_fallback(mut req: *mut aead_request, mut is_encrypt: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut ctx: *mut qcrypto_cipher_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_ctx);
    let mut aead_tfm: *mut crypto_aead = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_aead);
    let mut aes_req: *mut skcipher_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skcipher_request);
    let mut ahash_req: *mut ahash_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request);
    let mut nbytes: i32 = 0 as i32;
    let mut src: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut dst: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut _res: *mut skcipher_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skcipher_request);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut ahash_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tmp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_ret: {
        rc = ((22 as i32)).wrapping_neg();
        rctx = ((aead_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
        ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
        aead_tfm = crypto_aead_reqtfm(req);
        aes_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skcipher_request);
        ahash_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request);
        (*(rctx)).fb_aes_iv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        aes_req = { { let mut _res: *mut skcipher_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skcipher_request);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = skcipher_request_alloc_noprof((((&raw mut (*((*(ctx)).cipher_aes192_fb)).base)) as *mut crypto_skcipher), (3264 as u32));
    {
    }
} else {
    _res = skcipher_request_alloc_noprof((((&raw mut (*((*(ctx)).cipher_aes192_fb)).base)) as *mut crypto_skcipher), (3264 as u32));
}
_res } };
        if (!(!(aes_req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        ahash_req = { { let mut _res__1: *mut ahash_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = ahash_request_alloc_noprof((*(ctx)).ahash_aead_aes192_fb, (3264 as u32));
    {
    }
} else {
    _res__1 = ahash_request_alloc_noprof((*(ctx)).ahash_aead_aes192_fb, (3264 as u32));
}
_res__1 } };
        if (!(!(ahash_req).is_null())) {
            break '__lbl_ret;
        }
        (*(rctx)).fb_aes_req = aes_req;
        (*(rctx)).fb_hash_req = ahash_req;
        (*(rctx)).aead_req = req;
        src = scatterwalk_ffwd((((&raw mut (*(rctx)).fb_ablkcipher_src_sg)) as *mut scatterlist), (*(req)).src, (*(req)).assoclen);
        dst = scatterwalk_ffwd((((&raw mut (*(rctx)).fb_ablkcipher_dst_sg)) as *mut scatterlist), (*(req)).dst, (*(req)).assoclen);
        nbytes = (((*(req)).cryptlen) as i32);
        if (!(is_encrypt)) {
            { let __old = nbytes; let __nv = __old.wrapping_sub((((*(ctx)).authsize) as i32)); nbytes = __nv; __nv };
        }
        (*(rctx)).fb_ahash_length = ((((nbytes) as u32)).wrapping_add((*(req)).assoclen));
        (*(rctx)).fb_aes_src = src;
        (*(rctx)).fb_aes_dst = dst;
        (*(rctx)).fb_aes_cryptlen = ((nbytes) as u32);
        (*(rctx)).ivsize = crypto_aead_ivsize(aead_tfm);
        (*(rctx)).fb_aes_iv = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = kmemdup_noprof((((*(req)).iv) as *const core::ffi::c_void), (((*(rctx)).ivsize) as u64), (2080 as u32));
    {
    }
} else {
    _res__3 = kmemdup_noprof((((*(req)).iv) as *const core::ffi::c_void), (((*(rctx)).ivsize) as u64), (2080 as u32));
}
_res__3 } }) as *mut u8);
        if (!(!((*(rctx)).fb_aes_iv).is_null())) {
            break '__lbl_ret;
        }
        skcipher_request_set_crypt(aes_req, (*(rctx)).fb_aes_src, (*(rctx)).fb_aes_dst, (*(rctx)).fb_aes_cryptlen, (((*(rctx)).fb_aes_iv) as *mut core::ffi::c_void));
        if is_encrypt {
            ahash_request_set_crypt(ahash_req, (*(req)).dst, (((&raw mut (*(rctx)).fb_ahash_digest)) as *mut u8), (*(rctx)).fb_ahash_length);
        } else {
            ahash_request_set_crypt(ahash_req, (*(req)).src, (((&raw mut (*(rctx)).fb_ahash_digest)) as *mut u8), (*(rctx)).fb_ahash_length);
        }
        if is_encrypt {
            skcipher_request_set_callback(aes_req, (((1024 as i32)) as u32), Some(_aead_aes_fb_stage1_encrypt_complete), ((rctx) as *mut core::ffi::c_void));
            rc = crypto_skcipher_encrypt(aes_req);
            if ((rc) == ((0 as i32))) {
                memcpy((((((&raw mut (*(ctx)).iv)) as *mut u8)) as *mut core::ffi::c_void), (((*(rctx)).fb_aes_iv) as *const core::ffi::c_void), (((*(rctx)).ivsize) as u64));
                rc = _start_aead_aes_fb_stage2_hmac(rctx);
                if ((rc) == ((0 as i32))) {
                    scatterwalk_map_and_copy((((((&raw mut (*(rctx)).fb_ahash_digest)) as *mut u8)) as *mut core::ffi::c_void), dst, (*(req)).cryptlen, (*(ctx)).authsize, (1 as i32));
                }
            }
            if ((((rc) == (((115 as i32)).wrapping_neg()))) || (((rc) == (((16 as i32)).wrapping_neg())))) {
                return rc;
            }
            break '__lbl_ret;
        } else {
            ahash_request_set_callback(ahash_req, (((1024 as i32)) as u32), Some(_aead_aes_fb_stage1_ahash_complete), ((rctx) as *mut core::ffi::c_void));
            rc = crypto_ahash_digest(ahash_req);
            if ((rc) == ((0 as i32))) {
                tmp = (({ { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kmalloc_noprof((((*(ctx)).authsize) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kmalloc_noprof((((*(ctx)).authsize) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } }) as *mut u8);
                if (!(!(tmp).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_ret;
                }
                scatterwalk_map_and_copy(((tmp) as *mut core::ffi::c_void), src, (((*(req)).cryptlen).wrapping_sub((*(ctx)).authsize)), (*(ctx)).authsize, (0 as i32));
                if ((memcmp((((((&raw mut (*(rctx)).fb_ahash_digest)) as *mut u8)) as *const core::ffi::c_void), ((tmp) as *const core::ffi::c_void), (((*(ctx)).authsize) as u64))) != ((0 as i32))) {
                    rc = ((74 as i32)).wrapping_neg();
                } else {
                    rc = _start_aead_aes_fb_stage2_decrypt(rctx);
                }
                kfree(((tmp) as *const core::ffi::c_void));
            }
            if ((((rc) == (((115 as i32)).wrapping_neg()))) || (((rc) == (((16 as i32)).wrapping_neg())))) {
                return rc;
            }
            break '__lbl_ret;
        }
    } // label: ret
    if !(aes_req).is_null() {
        skcipher_request_free(aes_req);
    }
    if !(ahash_req).is_null() {
        ahash_request_free(ahash_req);
    }
    kfree((((*(rctx)).fb_aes_iv) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 3403
unsafe extern "C" fn _qcrypto_aead_encrypt_aes_cbc(mut req: *mut aead_request) -> i32 {
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    rctx = ((aead_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (1 as i32);
    (*(rctx)).alg = (((2 as i32)) as u32);
    (*(rctx)).dir = (0 as u32);
    (*(rctx)).mode = (0 as u32);
    (*(rctx)).iv = (*(req)).iv;
    (*(rctx)).aead_req = req;
    if (((*(ctx)).auth_alg) == ((((2 as i32)) as u32))) {
        { let __lp = ((&raw mut (*(pstat)).aead_sha1_aes_enc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut (*(pstat)).aead_sha256_aes_enc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (((((((*(ctx)).enc_key_len) == ((((24 as i32)) as u32)))) && (!((*(ctx)).cipher_aes192_fb).is_null()))) && (!((*(ctx)).ahash_aead_aes192_fb).is_null())) {
        return _qcrypto_aead_aes_192_fallback(req, ((1 as i32)) != 0);
    }
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 3433
unsafe extern "C" fn _qcrypto_aead_decrypt_aes_cbc(mut req: *mut aead_request) -> i32 {
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    rctx = ((aead_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (1 as i32);
    (*(rctx)).alg = (((2 as i32)) as u32);
    (*(rctx)).dir = (((1 as i32)) as u32);
    (*(rctx)).mode = (0 as u32);
    (*(rctx)).iv = (*(req)).iv;
    (*(rctx)).aead_req = req;
    if (((*(ctx)).auth_alg) == ((((2 as i32)) as u32))) {
        { let __lp = ((&raw mut (*(pstat)).aead_sha1_aes_dec)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut (*(pstat)).aead_sha256_aes_dec)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (((((((*(ctx)).enc_key_len) == ((((24 as i32)) as u32)))) && (!((*(ctx)).cipher_aes192_fb).is_null()))) && (!((*(ctx)).ahash_aead_aes192_fb).is_null())) {
        return _qcrypto_aead_aes_192_fallback(req, ((0 as i32)) != 0);
    }
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 3464
unsafe extern "C" fn _qcrypto_aead_encrypt_des_cbc(mut req: *mut aead_request) -> i32 {
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    rctx = ((aead_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (1 as i32);
    (*(rctx)).alg = (0 as u32);
    (*(rctx)).dir = (0 as u32);
    (*(rctx)).mode = (0 as u32);
    (*(rctx)).iv = (*(req)).iv;
    if (((*(ctx)).auth_alg) == ((((2 as i32)) as u32))) {
        { let __lp = ((&raw mut (*(pstat)).aead_sha1_des_enc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut (*(pstat)).aead_sha256_des_enc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 3487
unsafe extern "C" fn _qcrypto_aead_decrypt_des_cbc(mut req: *mut aead_request) -> i32 {
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    rctx = ((aead_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (1 as i32);
    (*(rctx)).alg = (0 as u32);
    (*(rctx)).dir = (((1 as i32)) as u32);
    (*(rctx)).mode = (0 as u32);
    (*(rctx)).iv = (*(req)).iv;
    if (((*(ctx)).auth_alg) == ((((2 as i32)) as u32))) {
        { let __lp = ((&raw mut (*(pstat)).aead_sha1_des_dec)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut (*(pstat)).aead_sha256_des_dec)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 3510
unsafe extern "C" fn _qcrypto_aead_encrypt_3des_cbc(mut req: *mut aead_request) -> i32 {
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    rctx = ((aead_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (1 as i32);
    (*(rctx)).alg = (((1 as i32)) as u32);
    (*(rctx)).dir = (0 as u32);
    (*(rctx)).mode = (0 as u32);
    (*(rctx)).iv = (*(req)).iv;
    if (((*(ctx)).auth_alg) == ((((2 as i32)) as u32))) {
        { let __lp = ((&raw mut (*(pstat)).aead_sha1_3des_enc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut (*(pstat)).aead_sha256_3des_enc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 3533
unsafe extern "C" fn _qcrypto_aead_decrypt_3des_cbc(mut req: *mut aead_request) -> i32 {
    let mut rctx: *mut qcrypto_cipher_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_cipher_req_ctx);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pstat: *mut crypto_stat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    rctx = ((aead_request_ctx(req)) as *mut qcrypto_cipher_req_ctx);
    (*(rctx)).aead = (1 as i32);
    (*(rctx)).alg = (((1 as i32)) as u32);
    (*(rctx)).dir = (((1 as i32)) as u32);
    (*(rctx)).mode = (0 as u32);
    (*(rctx)).iv = (*(req)).iv;
    if (((*(ctx)).auth_alg) == ((((2 as i32)) as u32))) {
        { let __lp = ((&raw mut (*(pstat)).aead_sha1_3des_dec)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut (*(pstat)).aead_sha256_3des_dec)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return _qcrypto_queue_req(cp, (*(ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 3556
unsafe extern "C" fn _sha_init(mut req: *mut ahash_request) -> i32 {
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    (*(rctx)).first_blk = (((1 as i32)) as u8);
    (*(rctx)).last_blk = (0 as u8);
    (*((((&raw mut (*(rctx)).byte_count)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    (*((((&raw mut (*(rctx)).byte_count)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
    (*((((&raw mut (*(rctx)).byte_count)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (0 as u32);
    (*((((&raw mut (*(rctx)).byte_count)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (0 as u32);
    (*(rctx)).trailing_buf_len = (0 as u32);
    (*(rctx)).count = (0 as u64);
    return (0 as i32);
}

// source line 3572
unsafe extern "C" fn _sha1_init(mut req: *mut ahash_request) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut pstat: *mut crypto_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_stat);
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    pstat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    _sha_init(req);
    (*(sha_ctx)).alg = (0 as u32);
    memset((((((((((&raw mut (*(rctx)).trailing_buf)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
    memcpy((((((((((&raw mut (*(rctx)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (_std_init_vector_sha1_uint8))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((20 as i32)) as u64));
    (*(sha_ctx)).diglen = (((20 as i32)) as u32);
    { let __lp = ((&raw mut (*(pstat)).sha1_digest)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as i32);
}

// source line 3591
unsafe extern "C" fn _sha256_init(mut req: *mut ahash_request) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut pstat: *mut crypto_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_stat);
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    pstat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    _sha_init(req);
    (*(sha_ctx)).alg = (((1 as i32)) as u32);
    memset((((((((((&raw mut (*(rctx)).trailing_buf)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
    memcpy((((((((((&raw mut (*(rctx)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (_std_init_vector_sha256_uint8))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u64));
    (*(sha_ctx)).diglen = (((32 as i32)) as u32);
    { let __lp = ((&raw mut (*(pstat)).sha256_digest)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as i32);
}

// source line 3611
unsafe extern "C" fn _sha1_export(mut req: *mut ahash_request, mut out: *mut core::ffi::c_void) -> i32 {
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    let mut out_ctx: *mut sha1_state = ((out) as *mut sha1_state);
    (*(out_ctx)).count = (*(rctx)).count;
    _byte_stream_to_words((((&raw mut (*(out_ctx)).state)) as *mut u32), (((&raw mut (*(rctx)).digest)) as *mut u8), (((20 as i32)) as u32));
    memcpy((((((&raw mut (*(out_ctx)).buffer)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(rctx)).trailing_buf)) as *mut u8)) as *const core::ffi::c_void), (((64 as i32)) as u64));
    return (0 as i32);
}

// source line 3623
unsafe extern "C" fn _sha1_hmac_export(mut req: *mut ahash_request, mut out: *mut core::ffi::c_void) -> i32 {
    return _sha1_export(req, out);
}

// source line 3631
unsafe extern "C" fn __sha1_import_common(mut req: *mut ahash_request, mut r#in: *const core::ffi::c_void, mut hmac: bool) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    let mut in_ctx: *mut sha1_state = ((r#in) as *mut sha1_state);
    let mut hw_count: u64 = (*(in_ctx)).count;
    (*(rctx)).count = (*(in_ctx)).count;
    memcpy((((((&raw mut (*(rctx)).trailing_buf)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(in_ctx)).buffer)) as *mut u8)) as *const core::ffi::c_void), (((64 as i32)) as u64));
    if (((*(in_ctx)).count) <= ((((64 as i32)) as u64))) {
        (*(rctx)).first_blk = (((1 as i32)) as u8);
    } else {
        (*(rctx)).first_blk = (0 as u8);
        if hmac {
            { let __old = hw_count; let __nv = __old.wrapping_add((((64 as i32)) as u64)); hw_count = __nv; __nv };
        }
    }
    (*((((&raw mut (*(rctx)).byte_count)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((hw_count) & ((((4294967232 as u32)) as u64)))) as u32);
    (*((((&raw mut (*(rctx)).byte_count)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((((hw_count) >> (((32 as i32)) as u32))) as u32);
    _words_to_byte_stream((((&raw mut (*(in_ctx)).state)) as *mut u32), (((&raw mut (*(rctx)).digest)) as *mut u8), (*(sha_ctx)).diglen);
    (*(rctx)).trailing_buf_len = (((((*(in_ctx)).count) & ((((63 as i32)) as u64)))) as u32);
    return (0 as i32);
}

// source line 3662
unsafe extern "C" fn _sha1_import(mut req: *mut ahash_request, mut r#in: *const core::ffi::c_void) -> i32 {
    return __sha1_import_common(req, r#in, ((0 as i32)) != 0);
}

// source line 3667
unsafe extern "C" fn _sha1_hmac_import(mut req: *mut ahash_request, mut r#in: *const core::ffi::c_void) -> i32 {
    return __sha1_import_common(req, r#in, ((1 as i32)) != 0);
}

// source line 3672
unsafe extern "C" fn _sha256_export(mut req: *mut ahash_request, mut out: *mut core::ffi::c_void) -> i32 {
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    let mut out_ctx: *mut sha256_state = ((out) as *mut sha256_state);
    (*(out_ctx)).count = (*(rctx)).count;
    _byte_stream_to_words((((&raw mut (*(out_ctx)).state)) as *mut u32), (((&raw mut (*(rctx)).digest)) as *mut u8), (((32 as i32)) as u32));
    memcpy((((((&raw mut (*(out_ctx)).buf)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(rctx)).trailing_buf)) as *mut u8)) as *const core::ffi::c_void), (((64 as i32)) as u64));
    return (0 as i32);
}

// source line 3684
unsafe extern "C" fn _sha256_hmac_export(mut req: *mut ahash_request, mut out: *mut core::ffi::c_void) -> i32 {
    return _sha256_export(req, out);
}

// source line 3689
unsafe extern "C" fn __sha256_import_common(mut req: *mut ahash_request, mut r#in: *const core::ffi::c_void, mut hmac: bool) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    let mut in_ctx: *mut sha256_state = ((r#in) as *mut sha256_state);
    let mut hw_count: u64 = (*(in_ctx)).count;
    (*(rctx)).count = (*(in_ctx)).count;
    memcpy((((((&raw mut (*(rctx)).trailing_buf)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(in_ctx)).buf)) as *mut u8)) as *const core::ffi::c_void), (((64 as i32)) as u64));
    if (((*(in_ctx)).count) <= ((((64 as i32)) as u64))) {
        (*(rctx)).first_blk = (((1 as i32)) as u8);
    } else {
        (*(rctx)).first_blk = (0 as u8);
        if hmac {
            { let __old = hw_count; let __nv = __old.wrapping_add((((64 as i32)) as u64)); hw_count = __nv; __nv };
        }
    }
    (*((((&raw mut (*(rctx)).byte_count)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((hw_count) & ((((4294967232 as u32)) as u64)))) as u32);
    (*((((&raw mut (*(rctx)).byte_count)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((((hw_count) >> (((32 as i32)) as u32))) as u32);
    _words_to_byte_stream((((&raw mut (*(in_ctx)).state)) as *mut u32), (((&raw mut (*(rctx)).digest)) as *mut u8), (*(sha_ctx)).diglen);
    (*(rctx)).trailing_buf_len = (((((*(in_ctx)).count) & ((((63 as i32)) as u64)))) as u32);
    return (0 as i32);
}

// source line 3724
unsafe extern "C" fn _sha256_import(mut req: *mut ahash_request, mut r#in: *const core::ffi::c_void) -> i32 {
    return __sha256_import_common(req, r#in, ((0 as i32)) != 0);
}

// source line 3729
unsafe extern "C" fn _sha256_hmac_import(mut req: *mut ahash_request, mut r#in: *const core::ffi::c_void) -> i32 {
    return __sha256_import_common(req, r#in, ((1 as i32)) != 0);
}

// source line 3734
unsafe extern "C" fn _copy_source(mut req: *mut ahash_request) -> i32 {
    let mut srctx: *mut qcrypto_sha_req_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_sha_req_ctx);
    let mut bytes: u32 = (0 as u32);
    let mut num_sg: u32 = (0 as u32);
    srctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    (*(srctx)).orig_src = (*(req)).src;
    (*(srctx)).data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((((*(req)).nbytes).wrapping_add((((64 as i32)) as u32)))) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((((*(req)).nbytes).wrapping_add((((64 as i32)) as u32)))) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (((*(srctx)).data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        { {
}
_printk(((b"\x013Mem Alloc fail rctx->data, err %ld for 0x%x\n\0".as_ptr()) as *const u8), __kforge_ptr_err((((*(srctx)).data) as *const core::ffi::c_void)), (((*(req)).nbytes).wrapping_add((((64 as i32)) as u32)))) };
        return ((12 as i32)).wrapping_neg();
    }
    num_sg = ((qcrypto_count_sg((*(req)).src, (((*(req)).nbytes) as i32))) as u32);
    bytes = ((qcrypto_sg_copy_to_buffer((*(req)).src, num_sg, (((*(srctx)).data) as *mut core::ffi::c_void), (((*(req)).nbytes) as u64))) as u32);
    if ((bytes) != ((*(req)).nbytes)) {
        { {
}
_printk(((b"\x014bytes copied=0x%x bytes to copy= 0x%x\n\0".as_ptr()) as *const u8), bytes, (*(req)).nbytes) };
    }
    sg_set_buf((((&raw mut (*(srctx)).dsg)) as *mut scatterlist), (((*(srctx)).data) as *const core::ffi::c_void), (*(req)).nbytes);
    sg_mark_end((((&raw mut (*(srctx)).dsg)) as *mut scatterlist));
    (*(req)).src = (((&raw mut (*(srctx)).dsg)) as *mut scatterlist);
    return (0 as i32);
}

// source line 3763
unsafe extern "C" fn _sha_update(mut req: *mut ahash_request, mut sha_block_size: u32) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut cp: *mut crypto_priv = (*(sha_ctx)).cp;
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    let mut total: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut num_sg: u32 = 0 as u32;
    let mut sg_last: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut k_src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sha_pad_len: u32 = (0 as u32);
    let mut trailing_buf_len: u32 = (0 as u32);
    let mut nbytes: u32 = 0 as u32;
    let mut offset: u32 = (0 as u32);
    let mut bytes: u32 = (0 as u32);
    let mut staging: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = (0 as i32);
    total = (((*(req)).nbytes).wrapping_add((*(rctx)).trailing_buf_len));
    len = (*(req)).nbytes;
    if ((total) <= (sha_block_size)) {
        k_src = (((((((&raw mut (*(rctx)).trailing_buf)) as *mut u8)).wrapping_offset(((*(rctx)).trailing_buf_len) as isize))) as *mut u8);
        num_sg = ((qcrypto_count_sg((*(req)).src, ((len) as i32))) as u32);
        bytes = ((qcrypto_sg_copy_to_buffer((*(req)).src, num_sg, ((k_src) as *mut core::ffi::c_void), ((len) as u64))) as u32);
        (*(rctx)).trailing_buf_len = total;
        return (0 as i32);
    }
    (*(rctx)).src = (*(req)).src;
    (*(rctx)).nbytes = (*(req)).nbytes;
    staging = (((((((((((&raw mut (*(rctx)).staging_dmabuf)) as *mut u8)) as u64)).wrapping_add((63 as u64)))) & ((!((63 as u64)))))) as *mut u8);
    memcpy(((staging) as *mut core::ffi::c_void), (((((&raw mut (*(rctx)).trailing_buf)) as *mut u8)) as *const core::ffi::c_void), (((*(rctx)).trailing_buf_len) as u64));
    k_src = (((((((&raw mut (*(rctx)).trailing_buf)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    sha_pad_len = ((((((total).wrapping_add(((sha_block_size).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((sha_block_size).wrapping_sub((((1 as i32)) as u32)))))))).wrapping_sub(total));
    trailing_buf_len = ((sha_block_size).wrapping_sub(sha_pad_len));
    offset = (((*(req)).nbytes).wrapping_sub(trailing_buf_len));
    if ((offset) != ((*(req)).nbytes)) {
        scatterwalk_map_and_copy(((k_src) as *mut core::ffi::c_void), (*(req)).src, offset, trailing_buf_len, (0 as i32));
    }
    nbytes = ((total).wrapping_sub(trailing_buf_len));
    num_sg = ((qcrypto_count_sg((*(req)).src, (((*(req)).nbytes) as i32))) as u32);
    len = (*(rctx)).trailing_buf_len;
    sg_last = (*(req)).src;
    '__kf_loop_1: while ((len) < (nbytes)) {
        if ((((len).wrapping_add((*(sg_last)).length))) > (nbytes)) {
            break '__kf_loop_1;
        }
        { let __old = len; let __nv = __old.wrapping_add((*(sg_last)).length); len = __nv; __nv };
        sg_last = sg_next(sg_last);
    }
    if ((*(rctx)).trailing_buf_len) != 0 {
        if ((*(cp)).ce_support).aligned_only {
            (*(rctx)).data2 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((((*(req)).nbytes).wrapping_add((((64 as i32)) as u32)))) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((((*(req)).nbytes).wrapping_add((((64 as i32)) as u32)))) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (((*(rctx)).data2) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                return ((12 as i32)).wrapping_neg();
            }
            memcpy((((*(rctx)).data2) as *mut core::ffi::c_void), ((staging) as *const core::ffi::c_void), (((*(rctx)).trailing_buf_len) as u64));
            memcpy(((((*(rctx)).data2).wrapping_offset(((*(rctx)).trailing_buf_len) as isize)) as *mut core::ffi::c_void), (((*(rctx)).data) as *const core::ffi::c_void), (((*((*(req)).src)).length) as u64));
            kfree_sensitive((((*(rctx)).data) as *const core::ffi::c_void));
            (*(rctx)).data = (*(rctx)).data2;
            sg_set_buf((((((((&raw mut (*(rctx)).sg)) as *mut scatterlist)).wrapping_offset(((0 as i32)) as isize))) as *mut scatterlist), (((*(rctx)).data) as *const core::ffi::c_void), (((*(rctx)).trailing_buf_len).wrapping_add((*((*(req)).src)).length)));
            (*(req)).src = (((&raw mut (*(rctx)).sg)) as *mut scatterlist);
            sg_mark_end((((((((&raw mut (*(rctx)).sg)) as *mut scatterlist)).wrapping_offset(((0 as i32)) as isize))) as *mut scatterlist));
        } else {
            sg_mark_end(sg_last);
            memset((((((&raw mut (*(rctx)).sg)) as *mut scatterlist)) as *mut core::ffi::c_void), (0 as i32), (64u64));
            sg_set_buf((((((((&raw mut (*(rctx)).sg)) as *mut scatterlist)).wrapping_offset(((0 as i32)) as isize))) as *mut scatterlist), ((staging) as *const core::ffi::c_void), (*(rctx)).trailing_buf_len);
            sg_mark_end((((((((&raw mut (*(rctx)).sg)) as *mut scatterlist)).wrapping_offset(((1 as i32)) as isize))) as *mut scatterlist));
            sg_chain((((&raw mut (*(rctx)).sg)) as *mut scatterlist), (((2 as i32)) as u32), (*(req)).src);
            (*(req)).src = (((&raw mut (*(rctx)).sg)) as *mut scatterlist);
        }
    } else {
        sg_mark_end(sg_last);
    }
    (*(req)).nbytes = nbytes;
    (*(rctx)).trailing_buf_len = trailing_buf_len;
    ret = _qcrypto_queue_req(cp, (*(sha_ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
    return ret;
}

// source line 3857
unsafe extern "C" fn _sha1_update(mut req: *mut ahash_request) -> i32 {
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut cp: *mut crypto_priv = (*(sha_ctx)).cp;
    if ((*(cp)).ce_support).aligned_only {
        if (_copy_source(req)) != 0 {
            return ((12 as i32)).wrapping_neg();
        }
    }
    { let __lp = ((&raw mut (*(rctx)).count)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(req)).nbytes) as u64)); *__lp = __nv; __nv };
    return _sha_update(req, (((64 as i32)) as u32));
}

// source line 3871
unsafe extern "C" fn _sha256_update(mut req: *mut ahash_request) -> i32 {
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut cp: *mut crypto_priv = (*(sha_ctx)).cp;
    if ((*(cp)).ce_support).aligned_only {
        if (_copy_source(req)) != 0 {
            return ((12 as i32)).wrapping_neg();
        }
    }
    { let __lp = ((&raw mut (*(rctx)).count)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(req)).nbytes) as u64)); *__lp = __nv; __nv };
    return _sha_update(req, (((64 as i32)) as u32));
}

// source line 3886
unsafe extern "C" fn _sha_final(mut req: *mut ahash_request, mut sha_block_size: u32) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut cp: *mut crypto_priv = (*(sha_ctx)).cp;
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    let mut ret: i32 = (0 as i32);
    let mut staging: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((*(cp)).ce_support).aligned_only {
        if (_copy_source(req)) != 0 {
            return ((12 as i32)).wrapping_neg();
        }
    }
    (*(rctx)).last_blk = (((1 as i32)) as u8);
    (*(rctx)).src = (*(req)).src;
    (*(rctx)).nbytes = (*(req)).nbytes;
    staging = (((((((((((&raw mut (*(rctx)).staging_dmabuf)) as *mut u8)) as u64)).wrapping_add((63 as u64)))) & ((!((63 as u64)))))) as *mut u8);
    memcpy(((staging) as *mut core::ffi::c_void), (((((&raw mut (*(rctx)).trailing_buf)) as *mut u8)) as *const core::ffi::c_void), (((*(rctx)).trailing_buf_len) as u64));
    sg_set_buf((((((((&raw mut (*(rctx)).sg)) as *mut scatterlist)).wrapping_offset(((0 as i32)) as isize))) as *mut scatterlist), ((staging) as *const core::ffi::c_void), (*(rctx)).trailing_buf_len);
    sg_mark_end((((((((&raw mut (*(rctx)).sg)) as *mut scatterlist)).wrapping_offset(((0 as i32)) as isize))) as *mut scatterlist));
    (*(req)).src = (((((((&raw mut (*(rctx)).sg)) as *mut scatterlist)).wrapping_offset(((0 as i32)) as isize))) as *mut scatterlist);
    (*(req)).nbytes = (*(rctx)).trailing_buf_len;
    ret = _qcrypto_queue_req(cp, (*(sha_ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
    return ret;
}

// source line 3919
unsafe extern "C" fn _sha1_final(mut req: *mut ahash_request) -> i32 {
    return _sha_final(req, (((64 as i32)) as u32));
}

// source line 3924
unsafe extern "C" fn _sha256_final(mut req: *mut ahash_request) -> i32 {
    return _sha_final(req, (((64 as i32)) as u32));
}

// source line 3929
unsafe extern "C" fn _sha_digest(mut req: *mut ahash_request) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    let mut cp: *mut crypto_priv = (*(sha_ctx)).cp;
    let mut ret: i32 = (0 as i32);
    if ((*(cp)).ce_support).aligned_only {
        if (_copy_source(req)) != 0 {
            return ((12 as i32)).wrapping_neg();
        }
    }
    (*(rctx)).src = (*(req)).src;
    (*(rctx)).nbytes = (*(req)).nbytes;
    (*(rctx)).first_blk = (((1 as i32)) as u8);
    (*(rctx)).last_blk = (((1 as i32)) as u8);
    ret = _qcrypto_queue_req(cp, (*(sha_ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
    return ret;
}

// source line 3951
unsafe extern "C" fn _sha1_digest(mut req: *mut ahash_request) -> i32 {
    _sha1_init(req);
    return _sha_digest(req);
}

// source line 3957
unsafe extern "C" fn _sha256_digest(mut req: *mut ahash_request) -> i32 {
    _sha256_init(req);
    return _sha_digest(req);
}

// source line 3964
unsafe extern "C" fn _crypto_sha_hmac_ahash_req_complete(mut data: *mut core::ffi::c_void, mut err: i32) {
    let mut ahash_req_complete: *mut completion = ((data) as *mut completion);
    if ((err) == (((115 as i32)).wrapping_neg())) {
        return;
    }
    complete(ahash_req_complete);
}

// source line 3979
unsafe extern "C" fn _sha_hmac_setkey(mut tfm: *mut crypto_ahash, mut key: *const u8, mut len: u32) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) as *mut qcrypto_sha_ctx);
    let mut in_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = (0 as i32);
    let mut sg: scatterlist = { let mut __init: scatterlist = core::mem::zeroed();
__init.page_link = (0 as u64);
__init };
    let mut ahash_req: *mut ahash_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request);
    let mut ahash_req_complete: completion = core::mem::zeroed::<completion>();
    ahash_req = { { let mut _res: *mut ahash_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = ahash_request_alloc_noprof(tfm, (3264 as u32));
    {
    }
} else {
    _res = ahash_request_alloc_noprof(tfm, (3264 as u32));
}
_res } };
    if ((ahash_req) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ahash_request))) {
        return ((12 as i32)).wrapping_neg();
    }
    init_completion((((&raw mut (ahash_req_complete))) as *mut completion));
    ahash_request_set_callback(ahash_req, (((1024 as i32)) as u32), Some(_crypto_sha_hmac_ahash_req_complete), (((((&raw mut (ahash_req_complete))) as *mut completion)) as *mut core::ffi::c_void));
    crypto_ahash_clear_flags(tfm, (((!((0 as i32)))) as u32));
    in_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((((len).wrapping_add((((64 as i32)) as u32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((((len).wrapping_add((((64 as i32)) as u32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((in_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        ahash_request_free(ahash_req);
        return ((12 as i32)).wrapping_neg();
    }
    memcpy(((in_buf) as *mut core::ffi::c_void), ((key) as *const core::ffi::c_void), ((len) as u64));
    sg_set_buf((((&raw mut (sg))) as *mut scatterlist), ((in_buf) as *const core::ffi::c_void), len);
    sg_mark_end((((&raw mut (sg))) as *mut scatterlist));
    ahash_request_set_crypt(ahash_req, (((&raw mut (sg))) as *mut scatterlist), (((((((&raw mut (*(sha_ctx)).authkey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), len);
    if (((*(sha_ctx)).alg) == ((0 as u32))) {
        ret = _sha1_digest(ahash_req);
    } else {
        ret = _sha256_digest(ahash_req);
    }
    if ((((ret) == (((115 as i32)).wrapping_neg()))) || (((ret) == (((16 as i32)).wrapping_neg())))) {
        ret = wait_for_completion_interruptible((((&raw mut (ahash_req_complete))) as *mut completion));
        reinit_completion((((&raw mut (*(sha_ctx)).ahash_req_complete)) as *mut completion));
    }
    kfree_sensitive(((in_buf) as *const core::ffi::c_void));
    ahash_request_free(ahash_req);
    return ret;
}

// source line 4028
unsafe extern "C" fn _sha1_hmac_setkey(mut tfm: *mut crypto_ahash, mut key: *const u8, mut len: u32) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) as *mut qcrypto_sha_ctx);
    let mut ret: i32 = (0 as i32);
    memset((((((((((&raw mut (*(sha_ctx)).authkey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
    if ((len) <= ((((64 as i32)) as u32))) {
        memcpy((((((((((&raw mut (*(sha_ctx)).authkey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((key) as *const core::ffi::c_void), ((len) as u64));
        (*(sha_ctx)).authkey_in_len = len;
    } else {
        (*(sha_ctx)).alg = (0 as u32);
        (*(sha_ctx)).diglen = (((20 as i32)) as u32);
        ret = _sha_hmac_setkey(tfm, key, len);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013SHA1 hmac setkey failed\n\0".as_ptr()) as *const u8)) };
        }
        (*(sha_ctx)).authkey_in_len = (((64 as i32)) as u32);
    }
    return ret;
}

// source line 4049
unsafe extern "C" fn _sha256_hmac_setkey(mut tfm: *mut crypto_ahash, mut key: *const u8, mut len: u32) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx((((&raw mut (*(tfm)).base)) as *mut crypto_tfm))) as *mut qcrypto_sha_ctx);
    let mut ret: i32 = (0 as i32);
    memset((((((((((&raw mut (*(sha_ctx)).authkey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
    if ((len) <= ((((64 as i32)) as u32))) {
        memcpy((((((((((&raw mut (*(sha_ctx)).authkey)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((key) as *const core::ffi::c_void), ((len) as u64));
        (*(sha_ctx)).authkey_in_len = len;
    } else {
        (*(sha_ctx)).alg = (((1 as i32)) as u32);
        (*(sha_ctx)).diglen = (((32 as i32)) as u32);
        ret = _sha_hmac_setkey(tfm, key, len);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013SHA256 hmac setkey failed\n\0".as_ptr()) as *const u8)) };
        }
        (*(sha_ctx)).authkey_in_len = (((64 as i32)) as u32);
    }
    return ret;
}

// source line 4071
unsafe extern "C" fn _sha_hmac_init_ihash(mut req: *mut ahash_request, mut sha_block_size: u32) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (sha_block_size))) { break '__kf_loop_1; }
            (*((((&raw mut (*(rctx)).trailing_buf)) as *mut u8)).wrapping_offset((i) as isize)) = (((((((*((((&raw mut (*(sha_ctx)).authkey)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) ^ ((54 as i32)))) as u8);
        }
    }
    (*(rctx)).trailing_buf_len = sha_block_size;
    return (0 as i32);
}

// source line 4085
unsafe extern "C" fn _sha1_hmac_init(mut req: *mut ahash_request) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut cp: *mut crypto_priv = (*(sha_ctx)).cp;
    let mut pstat: *mut crypto_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_stat);
    let mut ret: i32 = (0 as i32);
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    pstat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let __lp = ((&raw mut (*(pstat)).sha1_hmac_digest)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    _sha_init(req);
    memset((((((((((&raw mut (*(rctx)).trailing_buf)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
    memcpy((((((((((&raw mut (*(rctx)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (_std_init_vector_sha1_uint8))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((20 as i32)) as u64));
    (*(sha_ctx)).diglen = (((20 as i32)) as u32);
    if ((*(cp)).ce_support).sha_hmac {
        (*(sha_ctx)).alg = (((2 as i32)) as u32);
    } else {
        (*(sha_ctx)).alg = (0 as u32);
        ret = _sha_hmac_init_ihash(req, (((64 as i32)) as u32));
    }
    return ret;
}

// source line 4112
unsafe extern "C" fn _sha256_hmac_init(mut req: *mut ahash_request) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut cp: *mut crypto_priv = (*(sha_ctx)).cp;
    let mut pstat: *mut crypto_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_stat);
    let mut ret: i32 = (0 as i32);
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    pstat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let __lp = ((&raw mut (*(pstat)).sha256_hmac_digest)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    _sha_init(req);
    memset((((((((((&raw mut (*(rctx)).trailing_buf)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
    memcpy((((((((((&raw mut (*(rctx)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (_std_init_vector_sha256_uint8))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u64));
    (*(sha_ctx)).diglen = (((32 as i32)) as u32);
    if ((*(cp)).ce_support).sha_hmac {
        (*(sha_ctx)).alg = (((3 as i32)) as u32);
    } else {
        (*(sha_ctx)).alg = (((1 as i32)) as u32);
        ret = _sha_hmac_init_ihash(req, (((64 as i32)) as u32));
    }
    return ret;
}

// source line 4140
unsafe extern "C" fn _sha1_hmac_update(mut req: *mut ahash_request) -> i32 {
    return _sha1_update(req);
}

// source line 4145
unsafe extern "C" fn _sha256_hmac_update(mut req: *mut ahash_request) -> i32 {
    return _sha256_update(req);
}

// source line 4150
unsafe extern "C" fn _sha_hmac_outer_hash(mut req: *mut ahash_request, mut sha_digest_size: u32, mut sha_block_size: u32) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    let mut cp: *mut crypto_priv = (*(sha_ctx)).cp;
    let mut i: i32 = 0 as i32;
    let mut staging: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut p: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    staging = (((((((((((&raw mut (*(rctx)).staging_dmabuf)) as *mut u8)) as u64)).wrapping_add((63 as u64)))) & ((!((63 as u64)))))) as *mut u8);
    p = staging;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (sha_block_size))) { break '__kf_loop_1; }
            (*({ let __old = p; let __nv = (__old).wrapping_offset(1); p = __nv; __old })) = (((((((*((((&raw mut (*(sha_ctx)).authkey)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) ^ ((92 as i32)))) as u8);
        }
    }
    memcpy(((p) as *mut core::ffi::c_void), (((((((((&raw mut (*(rctx)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((sha_digest_size) as u64));
    sg_set_buf((((((((&raw mut (*(rctx)).sg)) as *mut scatterlist)).wrapping_offset(((0 as i32)) as isize))) as *mut scatterlist), ((staging) as *const core::ffi::c_void), ((sha_block_size).wrapping_add(sha_digest_size)));
    sg_mark_end((((((((&raw mut (*(rctx)).sg)) as *mut scatterlist)).wrapping_offset(((0 as i32)) as isize))) as *mut scatterlist));
    (*(rctx)).src = (*(req)).src;
    (*(rctx)).nbytes = (*(req)).nbytes;
    (*(req)).src = (((((((&raw mut (*(rctx)).sg)) as *mut scatterlist)).wrapping_offset(((0 as i32)) as isize))) as *mut scatterlist);
    (*(req)).nbytes = ((sha_block_size).wrapping_add(sha_digest_size));
    _sha_init(req);
    if (((*(sha_ctx)).alg) == ((0 as u32))) {
        memcpy((((((((((&raw mut (*(rctx)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (_std_init_vector_sha1_uint8))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((20 as i32)) as u64));
        (*(sha_ctx)).diglen = (((20 as i32)) as u32);
    } else {
        memcpy((((((((((&raw mut (*(rctx)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (_std_init_vector_sha256_uint8))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u64));
        (*(sha_ctx)).diglen = (((32 as i32)) as u32);
    }
    (*(rctx)).last_blk = (((1 as i32)) as u8);
    return _qcrypto_queue_req(cp, (*(sha_ctx)).pengine, (((&raw mut (*(req)).base)) as *mut crypto_async_request));
}

// source line 4192
unsafe extern "C" fn _sha_hmac_inner_hash(mut req: *mut ahash_request, mut sha_digest_size: u32, mut sha_block_size: u32) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut areq: *mut ahash_request = (*(sha_ctx)).ahash_req;
    let mut cp: *mut crypto_priv = (*(sha_ctx)).cp;
    let mut ret: i32 = (0 as i32);
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    let mut staging: *mut u8 = (((((((((((&raw mut (*(rctx)).staging_dmabuf)) as *mut u8)) as u64)).wrapping_add((63 as u64)))) & ((!((63 as u64)))))) as *mut u8);
    memcpy(((staging) as *mut core::ffi::c_void), (((((&raw mut (*(rctx)).trailing_buf)) as *mut u8)) as *const core::ffi::c_void), (((*(rctx)).trailing_buf_len) as u64));
    sg_set_buf((((((((&raw mut (*(rctx)).sg)) as *mut scatterlist)).wrapping_offset(((0 as i32)) as isize))) as *mut scatterlist), ((staging) as *const core::ffi::c_void), (*(rctx)).trailing_buf_len);
    sg_mark_end((((((((&raw mut (*(rctx)).sg)) as *mut scatterlist)).wrapping_offset(((0 as i32)) as isize))) as *mut scatterlist));
    ahash_request_set_crypt(areq, (((((((&raw mut (*(rctx)).sg)) as *mut scatterlist)).wrapping_offset(((0 as i32)) as isize))) as *mut scatterlist), (((((((&raw mut (*(rctx)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (*(rctx)).trailing_buf_len);
    (*(rctx)).last_blk = (((1 as i32)) as u8);
    ret = _qcrypto_queue_req(cp, (*(sha_ctx)).pengine, (((&raw mut (*(areq)).base)) as *mut crypto_async_request));
    if ((((ret) == (((115 as i32)).wrapping_neg()))) || (((ret) == (((16 as i32)).wrapping_neg())))) {
        ret = wait_for_completion_interruptible((((&raw mut (*(sha_ctx)).ahash_req_complete)) as *mut completion));
        reinit_completion((((&raw mut (*(sha_ctx)).ahash_req_complete)) as *mut completion));
    }
    return ret;
}

// source line 4222
unsafe extern "C" fn _sha1_hmac_final(mut req: *mut ahash_request) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut cp: *mut crypto_priv = (*(sha_ctx)).cp;
    let mut ret: i32 = (0 as i32);
    if ((*(cp)).ce_support).sha_hmac {
        return _sha_final(req, (((64 as i32)) as u32));
    }
    ret = _sha_hmac_inner_hash(req, (((20 as i32)) as u32), (((64 as i32)) as u32));
    if (ret) != 0 {
        return ret;
    }
    return _sha_hmac_outer_hash(req, (((20 as i32)) as u32), (((64 as i32)) as u32));
}

// source line 4236
unsafe extern "C" fn _sha256_hmac_final(mut req: *mut ahash_request) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut cp: *mut crypto_priv = (*(sha_ctx)).cp;
    let mut ret: i32 = (0 as i32);
    if ((*(cp)).ce_support).sha_hmac {
        return _sha_final(req, (((64 as i32)) as u32));
    }
    ret = _sha_hmac_inner_hash(req, (((32 as i32)) as u32), (((64 as i32)) as u32));
    if (ret) != 0 {
        return ret;
    }
    return _sha_hmac_outer_hash(req, (((32 as i32)) as u32), (((64 as i32)) as u32));
}

// source line 4253
unsafe extern "C" fn _sha1_hmac_digest(mut req: *mut ahash_request) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut pstat: *mut crypto_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_stat);
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    pstat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let __lp = ((&raw mut (*(pstat)).sha1_hmac_digest)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    _sha_init(req);
    memcpy((((((((((&raw mut (*(rctx)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (_std_init_vector_sha1_uint8))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((20 as i32)) as u64));
    (*(sha_ctx)).diglen = (((20 as i32)) as u32);
    (*(sha_ctx)).alg = (((2 as i32)) as u32);
    return _sha_digest(req);
}

// source line 4271
unsafe extern "C" fn _sha256_hmac_digest(mut req: *mut ahash_request) -> i32 {
    let mut sha_ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut pstat: *mut crypto_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_stat);
    let mut rctx: *mut qcrypto_sha_req_ctx = ((ahash_request_ctx(req)) as *mut qcrypto_sha_req_ctx);
    pstat = (((&raw mut (_qcrypto_stat))) as *mut crypto_stat);
    { let __lp = ((&raw mut (*(pstat)).sha256_hmac_digest)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    _sha_init(req);
    memcpy((((((((((&raw mut (*(rctx)).digest)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (_std_init_vector_sha256_uint8))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u64));
    (*(sha_ctx)).diglen = (((32 as i32)) as u32);
    (*(sha_ctx)).alg = (((3 as i32)) as u32);
    return _sha_digest(req);
}

// source line 4289
unsafe extern "C" fn _qcrypto_prefix_alg_cra_name(mut cra_name: *mut u8, mut size: u32) -> i32 {
    let mut new_cra_name: [u8; 128] = [113u8, 99u8, 111u8, 109u8, 45u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
    if ((((size) as u64)) >= ((((((128 as i32)) as u64)).wrapping_sub(strlen(((b"qcom-\0".as_ptr()) as *const u8)))))) {
        return ((22 as i32)).wrapping_neg();
    }
    strlcat((((&raw mut (new_cra_name))) as *mut u8), ((cra_name) as *const u8), (((128 as i32)) as u64));
    sized_strscpy(cra_name, (((((&raw mut (new_cra_name))) as *mut u8)) as *const u8), (((128 as i32)) as u64));
    return (0 as i32);
}

// source line 4301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcrypto_cipher_set_device(mut req: *mut skcipher_request, mut dev: u32) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pengine: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    pengine = _qrypto_find_pengine_device(cp, dev);
    if ((pengine) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine))) {
        return ((19 as i32)).wrapping_neg();
    }
    (*(ctx)).pengine = pengine;
    return (0 as i32);
}

// source line 4317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcrypto_cipher_set_device_hw(mut req: *mut skcipher_request, mut dev: u32, mut hw_inst: u32) -> i32 {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pengine: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    pengine = _qrypto_find_pengine_device_hw(cp, dev, hw_inst);
    if ((pengine) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine))) {
        return ((19 as i32)).wrapping_neg();
    }
    (*(ctx)).pengine = pengine;
    return (0 as i32);
}

// source line 4333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcrypto_aead_set_device(mut req: *mut aead_request, mut dev: u32) -> i32 {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pengine: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    pengine = _qrypto_find_pengine_device(cp, dev);
    if ((pengine) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine))) {
        return ((19 as i32)).wrapping_neg();
    }
    (*(ctx)).pengine = pengine;
    return (0 as i32);
}

// source line 4348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcrypto_ahash_set_device(mut req: *mut ahash_request, mut dev: u32) -> i32 {
    let mut ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    let mut pengine: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    pengine = _qrypto_find_pengine_device(cp, dev);
    if ((pengine) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine))) {
        return ((19 as i32)).wrapping_neg();
    }
    (*(ctx)).pengine = pengine;
    return (0 as i32);
}

// source line 4363
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcrypto_cipher_set_flag(mut req: *mut skcipher_request, mut flags: u32) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    if (((((flags) & ((((1 as i32)) as u32)))) != 0) && ((!((((*(cp)).platform_support).hw_key_support) != 0)))) {
        { {
}
_printk(((b"\x013%s HW key usage not supported\n\0".as_ptr()) as *const u8), ((b"qcrypto_cipher_set_flag\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((flags) | ((*(ctx)).flags))) & ((((255 as i32)) as u32)))) == ((((255 as i32)) as u32))) {
        { {
}
_printk(((b"\x013%s Cannot set all key flags\n\0".as_ptr()) as *const u8), ((b"qcrypto_cipher_set_flag\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(ctx)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (flags)); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 4385
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcrypto_aead_set_flag(mut req: *mut aead_request, mut flags: u32) -> i32 {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    if (((((flags) & ((((1 as i32)) as u32)))) != 0) && ((!((((*(cp)).platform_support).hw_key_support) != 0)))) {
        { {
}
_printk(((b"\x013%s HW key usage not supported\n\0".as_ptr()) as *const u8), ((b"qcrypto_aead_set_flag\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((flags) | ((*(ctx)).flags))) & ((((255 as i32)) as u32)))) == ((((255 as i32)) as u32))) {
        { {
}
_printk(((b"\x013%s Cannot set all key flags\n\0".as_ptr()) as *const u8), ((b"qcrypto_aead_set_flag\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(ctx)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (flags)); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 4406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcrypto_ahash_set_flag(mut req: *mut ahash_request, mut flags: u32) -> i32 {
    let mut ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    let mut cp: *mut crypto_priv = (*(ctx)).cp;
    if (((((flags) & ((((1 as i32)) as u32)))) != 0) && ((!((((*(cp)).platform_support).hw_key_support) != 0)))) {
        { {
}
_printk(((b"\x013%s HW key usage not supported\n\0".as_ptr()) as *const u8), ((b"qcrypto_ahash_set_flag\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((flags) | ((*(ctx)).flags))) & ((((255 as i32)) as u32)))) == ((((255 as i32)) as u32))) {
        { {
}
_printk(((b"\x013%s Cannot set all key flags\n\0".as_ptr()) as *const u8), ((b"qcrypto_ahash_set_flag\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(ctx)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (flags)); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 4427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcrypto_cipher_clear_flag(mut req: *mut skcipher_request, mut flags: u32) -> i32 {
    let mut tfm: *mut crypto_skcipher = crypto_skcipher_reqtfm(req);
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_skcipher_ctx(tfm)) as *mut qcrypto_cipher_ctx);
    { let __lp = ((&raw mut (*(ctx)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(flags)))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 4439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcrypto_aead_clear_flag(mut req: *mut aead_request, mut flags: u32) -> i32 {
    let mut ctx: *mut qcrypto_cipher_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_cipher_ctx);
    { let __lp = ((&raw mut (*(ctx)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(flags)))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 4449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qcrypto_ahash_clear_flag(mut req: *mut ahash_request, mut flags: u32) -> i32 {
    let mut ctx: *mut qcrypto_sha_ctx = ((crypto_tfm_ctx(((*(req)).base).tfm)) as *mut qcrypto_sha_ctx);
    { let __lp = ((&raw mut (*(ctx)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(flags)))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 4892
unsafe extern "C" fn _qcrypto_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cp: *mut crypto_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_priv);
    let mut i: i32 = 0 as i32;
    let mut platform_support: *mut msm_ce_hw_support = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ce_hw_support);
    let mut pengine: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut flags: u64 = 0 as u64;
    let mut pqcrypto_req_control: *mut qcrypto_req_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_req_control);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__3: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut q_alg: *mut qcrypto_alg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_alg);
    let mut q_alg__4: *mut qcrypto_alg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_alg);
    let mut q_alg__5: *mut qcrypto_alg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_alg);
    let mut q_alg__6: *mut qcrypto_alg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_alg);
    let mut q_alg__7: *mut qcrypto_alg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_alg);
    let mut q_alg__8: *mut qcrypto_alg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_alg);
    let mut q_alg__9: *mut qcrypto_alg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_alg);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_exit_kzfree: {
        '__lbl_exit_free_pdata: {
            '__lbl_exit_qce_close: {
                '__lbl_exit_unlock_mutex: {
                    '__lbl_err: {
                        rc = (0 as i32);
                        cp = (((&raw mut (qcrypto_dev))) as *mut crypto_priv);
                        pqcrypto_req_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_req_control);
                        pengine = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut crypto_engine);
                        if (!(!(pengine).is_null())) {
                            return ((12 as i32)).wrapping_neg();
                        }
                        (*(pengine)).icc_path = of_icc_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"data_path\0".as_ptr()) as *const u8));
                        if __kforge_is_err((((*(pengine)).icc_path) as *const core::ffi::c_void)) {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"failed to get icc path\n\0".as_ptr()) as *const u8));
 };
                            rc = ((__kforge_ptr_err((((*(pengine)).icc_path) as *const core::ffi::c_void))) as i32);
                            break '__lbl_exit_kzfree;
                        }
                        (*(pengine)).bw_state = (0 as u32);
                        rc = icc_set_bw((*(pengine)).icc_path, (((384 as i32)) as u32), (((384 as i32)) as u32));
                        if (rc) != 0 {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"failed to set high bandwidth\n\0".as_ptr()) as *const u8));
 };
                            break '__lbl_exit_kzfree;
                        }
                        handle = qce_open(pdev, (((&raw mut (rc))) as *mut i32));
                        if ((handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                            rc = ((19 as i32)).wrapping_neg();
                            break '__lbl_exit_free_pdata;
                        }
                        rc = icc_set_bw((*(pengine)).icc_path, (0 as u32), (0 as u32));
                        if (rc) != 0 {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"failed to set low bandwidth\n\0".as_ptr()) as *const u8));
 };
                            break '__lbl_exit_qce_close;
                        }
                        platform_set_drvdata(pdev, ((pengine) as *mut core::ffi::c_void));
                        (*(pengine)).qce = handle;
                        (*(pengine)).pcp = cp;
                        (*(pengine)).pdev = pdev;
                        (*(pengine)).signature = (3735928559 as u32);
                        timer_init_key((((&raw mut (*(pengine)).bw_reaper_timer)) as *mut timer_list), Some(qcrypto_bw_reaper_timer_callback), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                        {
                            {
                                __init_work((((&raw mut (*(pengine)).bw_reaper_ws)) as *mut work_struct), (0 as i32));
                                (*((((&raw mut (*(pengine)).bw_reaper_ws)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(pengine)).bw_reaper_ws)) as *mut work_struct))).entry)) as *mut list_head));
                                (*((((&raw mut (*(pengine)).bw_reaper_ws)) as *mut work_struct))).func = Some(qcrypto_bw_reaper_work);
                            }
                        }
                        {
                            {
                                __init_work((((&raw mut (*(pengine)).bw_allocate_ws)) as *mut work_struct), (0 as i32));
                                (*((((&raw mut (*(pengine)).bw_allocate_ws)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(pengine)).bw_allocate_ws)) as *mut work_struct))).entry)) as *mut list_head));
                                (*((((&raw mut (*(pengine)).bw_allocate_ws)) as *mut work_struct))).func = Some(qcrypto_bw_allocate_work);
                            }
                        }
                        (*(pengine)).high_bw_req = ((0 as i32)) != 0;
                        (*(pengine)).active_seq = (0 as u32);
                        (*(pengine)).last_active_seq = (0 as u32);
                        (*(pengine)).check_flag = ((0 as i32)) != 0;
                        (*(pengine)).max_req_used = (0 as u32);
                        (*(pengine)).issue_req = ((0 as i32)) != 0;
                        crypto_init_queue((((&raw mut (*(pengine)).req_queue)) as *mut crypto_queue), (((768 as i32)) as u32));
                        mutex_lock((((&raw mut (*(cp)).engine_lock)) as *mut mutex));
                        { let __lp = ((&raw mut (*(cp)).total_units)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        (*(pengine)).unit = (((*(cp)).total_units) as u32);
                        {
                            {
                                (1 as i32);
                                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
                            }
                            {
                            }
                            {
                            }
                        }
                        (*(pengine)).first_engine = (list_empty((((((&raw mut (*(cp)).engine_list)) as *mut list_head)) as *const list_head))) != 0;
                        if (*(pengine)).first_engine {
                            (*(cp)).first_engine = pengine;
                        }
                        list_add_tail((((&raw mut (*(pengine)).elist)) as *mut list_head), (((&raw mut (*(cp)).engine_list)) as *mut list_head));
                        (*(cp)).next_engine = pengine;
                        spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
                        qce_hw_support((*(pengine)).qce, (((&raw mut (*(cp)).ce_support)) as *mut ce_hw_support));
                        (*(pengine)).ce_hw_instance = ((*(cp)).ce_support).ce_hw_instance;
                        (*(pengine)).max_req = ((*(cp)).ce_support).max_request;
                        pqcrypto_req_control = (({ { let mut _res__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__3: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__2 = _kmalloc_array_noprof((((*(pengine)).max_req) as u64), (40u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__2 = _kmalloc_array_noprof((((*(pengine)).max_req) as u64), (40u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__2 } }) as *mut qcrypto_req_control);
                        if ((pqcrypto_req_control) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_req_control))) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_exit_unlock_mutex;
                        }
                        qcrypto_init_req_control(pengine, pqcrypto_req_control);
                        if ((*(cp)).ce_support).bam {
                            ((*(cp)).platform_support).ce_shared = ((((*(cp)).ce_support).is_shared) as u32);
                            ((*(cp)).platform_support).shared_ce_resource = (0 as u32);
                            ((*(cp)).platform_support).hw_key_support = ((((*(cp)).ce_support).hw_key) as u32);
                            ((*(cp)).platform_support).sha_hmac = (((1 as i32)) as u32);
                            (*(pengine)).ce_device = ((*(cp)).ce_support).ce_device;
                        } else {
                            platform_support = ((((*(pdev)).dev).platform_data) as *mut msm_ce_hw_support);
                            ((*(cp)).platform_support).ce_shared = (*(platform_support)).ce_shared;
                            ((*(cp)).platform_support).shared_ce_resource = (*(platform_support)).shared_ce_resource;
                            ((*(cp)).platform_support).hw_key_support = (*(platform_support)).hw_key_support;
                            ((*(cp)).platform_support).sha_hmac = (*(platform_support)).sha_hmac;
                        }
                        if (((*(cp)).total_units) != ((1 as i32))) {
                            break '__lbl_exit_unlock_mutex;
                        }
                        {
                            i = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u64)) < ((7 as u64)))) { break '__kf_loop_1; }
                                q_alg = _qcrypto_cipher_alg_alloc(cp, (((((((&raw mut (_qcrypto_sk_cipher_algos))) as *mut skcipher_alg)).wrapping_offset((i) as isize))) as *mut skcipher_alg));
                                if __kforge_is_err(((q_alg) as *const core::ffi::c_void)) {
                                    rc = ((__kforge_ptr_err(((q_alg) as *const core::ffi::c_void))) as i32);
                                    break '__lbl_err;
                                }
                                if ((*(cp)).ce_support).use_sw_aes_cbc_ecb_ctr_algo {
                                    rc = _qcrypto_prefix_alg_cra_name((((&raw mut (((*(q_alg)).cipher_alg).base).cra_name)) as *mut u8), ((strlen((((((&raw mut (((*(q_alg)).cipher_alg).base).cra_name)) as *mut u8)) as *const u8))) as u32));
                                    if (rc) != 0 {
                                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"The algorithm name %s is too long.\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg)).cipher_alg).base).cra_name)) as *mut u8));
 };
                                        kfree(((q_alg) as *const core::ffi::c_void));
                                        break '__lbl_err;
                                    }
                                }
                                rc = crypto_register_skcipher((((&raw mut (*(q_alg)).cipher_alg)) as *mut skcipher_alg));
                                if (rc) != 0 {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s alg registration failed\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg)).cipher_alg).base).cra_driver_name)) as *mut u8));
 };
                                    kfree_sensitive(((q_alg) as *const core::ffi::c_void));
                                } else {
                                    list_add_tail((((&raw mut (*(q_alg)).entry)) as *mut list_head), (((&raw mut (*(cp)).alg_list)) as *mut list_head));
                                    { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg)).cipher_alg).base).cra_driver_name)) as *mut u8));
 };
                                }
                            }
                        }
                        if ((*(cp)).ce_support).aes_xts {
                            q_alg__4 = _qcrypto_cipher_alg_alloc(cp, (((&raw mut (_qcrypto_sk_cipher_xts_algo))) as *mut skcipher_alg));
                            if __kforge_is_err(((q_alg__4) as *const core::ffi::c_void)) {
                                rc = ((__kforge_ptr_err(((q_alg__4) as *const core::ffi::c_void))) as i32);
                                break '__lbl_err;
                            }
                            if ((*(cp)).ce_support).use_sw_aes_xts_algo {
                                rc = _qcrypto_prefix_alg_cra_name((((&raw mut (((*(q_alg__4)).cipher_alg).base).cra_name)) as *mut u8), ((strlen((((((&raw mut (((*(q_alg__4)).cipher_alg).base).cra_name)) as *mut u8)) as *const u8))) as u32));
                                if (rc) != 0 {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"The algorithm name %s is too long.\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg__4)).cipher_alg).base).cra_name)) as *mut u8));
 };
                                    kfree(((q_alg__4) as *const core::ffi::c_void));
                                    break '__lbl_err;
                                }
                            }
                            rc = crypto_register_skcipher((((&raw mut (*(q_alg__4)).cipher_alg)) as *mut skcipher_alg));
                            if (rc) != 0 {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s alg registration failed\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg__4)).cipher_alg).base).cra_driver_name)) as *mut u8));
 };
                                kfree_sensitive(((q_alg__4) as *const core::ffi::c_void));
                            } else {
                                list_add_tail((((&raw mut (*(q_alg__4)).entry)) as *mut list_head), (((&raw mut (*(cp)).alg_list)) as *mut list_head));
                                { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg__4)).cipher_alg).base).cra_driver_name)) as *mut u8));
 };
                            }
                        }
                        {
                            i = (0 as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_2; }
                                q_alg__5 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_alg);
                                q_alg__5 = _qcrypto_sha_alg_alloc(cp, (((((((&raw mut (_qcrypto_ahash_algos))) as *mut ahash_alg)).wrapping_offset((i) as isize))) as *mut ahash_alg));
                                if __kforge_is_err(((q_alg__5) as *const core::ffi::c_void)) {
                                    rc = ((__kforge_ptr_err(((q_alg__5) as *const core::ffi::c_void))) as i32);
                                    break '__lbl_err;
                                }
                                if ((*(cp)).ce_support).use_sw_ahash_algo {
                                    rc = _qcrypto_prefix_alg_cra_name((((&raw mut ((((*(q_alg__5)).sha_alg).halg).base).cra_name)) as *mut u8), ((strlen((((((&raw mut ((((*(q_alg__5)).sha_alg).halg).base).cra_name)) as *mut u8)) as *const u8))) as u32));
                                    if (rc) != 0 {
                                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"The algorithm name %s is too long.\n\0".as_ptr()) as *const u8), (((&raw mut ((((*(q_alg__5)).sha_alg).halg).base).cra_name)) as *mut u8));
 };
                                        kfree(((q_alg__5) as *const core::ffi::c_void));
                                        break '__lbl_err;
                                    }
                                }
                                rc = crypto_register_ahash((((&raw mut (*(q_alg__5)).sha_alg)) as *mut ahash_alg));
                                if (rc) != 0 {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s alg registration failed\n\0".as_ptr()) as *const u8), (((&raw mut ((((*(q_alg__5)).sha_alg).halg).base).cra_driver_name)) as *mut u8));
 };
                                    kfree_sensitive(((q_alg__5) as *const core::ffi::c_void));
                                } else {
                                    list_add_tail((((&raw mut (*(q_alg__5)).entry)) as *mut list_head), (((&raw mut (*(cp)).alg_list)) as *mut list_head));
                                    { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut ((((*(q_alg__5)).sha_alg).halg).base).cra_driver_name)) as *mut u8));
 };
                                }
                            }
                        }
                        if (((((((((*(cp)).ce_support).sha1_hmac_20) as i32)) != 0) || ((((((*(cp)).ce_support).sha1_hmac) as i32)) != 0))) || ((((((*(cp)).ce_support).sha_hmac) as i32)) != 0)) {
                            {
                                i = (0 as i32);
                                let mut __kf_first_3: bool = true;
                                '__kf_loop_3: loop {
                                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((((i) as u64)) < ((3 as u64)))) { break '__kf_loop_3; }
                                    q_alg__6 = _qcrypto_aead_alg_alloc(cp, (((((((&raw mut (_qcrypto_aead_sha1_hmac_algos))) as *mut aead_alg)).wrapping_offset((i) as isize))) as *mut aead_alg));
                                    if __kforge_is_err(((q_alg__6) as *const core::ffi::c_void)) {
                                        rc = ((__kforge_ptr_err(((q_alg__6) as *const core::ffi::c_void))) as i32);
                                        break '__lbl_err;
                                    }
                                    if ((*(cp)).ce_support).use_sw_aead_algo {
                                        rc = _qcrypto_prefix_alg_cra_name((((&raw mut (((*(q_alg__6)).aead_alg).base).cra_name)) as *mut u8), ((strlen((((((&raw mut (((*(q_alg__6)).aead_alg).base).cra_name)) as *mut u8)) as *const u8))) as u32));
                                        if (rc) != 0 {
                                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"The algorithm name %s is too long.\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg__6)).aead_alg).base).cra_name)) as *mut u8));
 };
                                            kfree(((q_alg__6) as *const core::ffi::c_void));
                                            break '__lbl_err;
                                        }
                                    }
                                    rc = crypto_register_aead((((&raw mut (*(q_alg__6)).aead_alg)) as *mut aead_alg));
                                    if (rc) != 0 {
                                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s alg registration failed\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg__6)).aead_alg).base).cra_driver_name)) as *mut u8));
 };
                                        kfree(((q_alg__6) as *const core::ffi::c_void));
                                    } else {
                                        list_add_tail((((&raw mut (*(q_alg__6)).entry)) as *mut list_head), (((&raw mut (*(cp)).alg_list)) as *mut list_head));
                                        { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg__6)).aead_alg).base).cra_driver_name)) as *mut u8));
 };
                                    }
                                }
                            }
                        }
                        if ((*(cp)).ce_support).sha_hmac {
                            {
                                i = (0 as i32);
                                let mut __kf_first_4: bool = true;
                                '__kf_loop_4: loop {
                                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((((i) as u64)) < ((3 as u64)))) { break '__kf_loop_4; }
                                    q_alg__7 = _qcrypto_aead_alg_alloc(cp, (((((((&raw mut (_qcrypto_aead_sha256_hmac_algos))) as *mut aead_alg)).wrapping_offset((i) as isize))) as *mut aead_alg));
                                    if __kforge_is_err(((q_alg__7) as *const core::ffi::c_void)) {
                                        rc = ((__kforge_ptr_err(((q_alg__7) as *const core::ffi::c_void))) as i32);
                                        break '__lbl_err;
                                    }
                                    if ((*(cp)).ce_support).use_sw_aead_algo {
                                        rc = _qcrypto_prefix_alg_cra_name((((&raw mut (((*(q_alg__7)).aead_alg).base).cra_name)) as *mut u8), ((strlen((((((&raw mut (((*(q_alg__7)).aead_alg).base).cra_name)) as *mut u8)) as *const u8))) as u32));
                                        if (rc) != 0 {
                                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"The algorithm name %s is too long.\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg__7)).aead_alg).base).cra_name)) as *mut u8));
 };
                                            kfree(((q_alg__7) as *const core::ffi::c_void));
                                            break '__lbl_err;
                                        }
                                    }
                                    rc = crypto_register_aead((((&raw mut (*(q_alg__7)).aead_alg)) as *mut aead_alg));
                                    if (rc) != 0 {
                                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s alg registration failed\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg__7)).aead_alg).base).cra_driver_name)) as *mut u8));
 };
                                        kfree(((q_alg__7) as *const core::ffi::c_void));
                                    } else {
                                        list_add_tail((((&raw mut (*(q_alg__7)).entry)) as *mut list_head), (((&raw mut (*(cp)).alg_list)) as *mut list_head));
                                        { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg__7)).aead_alg).base).cra_driver_name)) as *mut u8));
 };
                                    }
                                }
                            }
                        }
                        if (((((((*(cp)).ce_support).sha_hmac) as i32)) != 0) || ((((*(cp)).platform_support).sha_hmac) != 0)) {
                            {
                                i = (0 as i32);
                                let mut __kf_first_5: bool = true;
                                '__kf_loop_5: loop {
                                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_5; }
                                    q_alg__8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qcrypto_alg);
                                    q_alg__8 = _qcrypto_sha_alg_alloc(cp, (((((((&raw mut (_qcrypto_sha_hmac_algos))) as *mut ahash_alg)).wrapping_offset((i) as isize))) as *mut ahash_alg));
                                    if __kforge_is_err(((q_alg__8) as *const core::ffi::c_void)) {
                                        rc = ((__kforge_ptr_err(((q_alg__8) as *const core::ffi::c_void))) as i32);
                                        break '__lbl_err;
                                    }
                                    if ((*(cp)).ce_support).use_sw_hmac_algo {
                                        rc = _qcrypto_prefix_alg_cra_name((((&raw mut ((((*(q_alg__8)).sha_alg).halg).base).cra_name)) as *mut u8), ((strlen((((((&raw mut ((((*(q_alg__8)).sha_alg).halg).base).cra_name)) as *mut u8)) as *const u8))) as u32));
                                        if (rc) != 0 {
                                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"The algorithm name %s is too long.\n\0".as_ptr()) as *const u8), (((&raw mut ((((*(q_alg__8)).sha_alg).halg).base).cra_name)) as *mut u8));
 };
                                            kfree(((q_alg__8) as *const core::ffi::c_void));
                                            break '__lbl_err;
                                        }
                                    }
                                    rc = crypto_register_ahash((((&raw mut (*(q_alg__8)).sha_alg)) as *mut ahash_alg));
                                    if (rc) != 0 {
                                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s alg registration failed\n\0".as_ptr()) as *const u8), (((&raw mut ((((*(q_alg__8)).sha_alg).halg).base).cra_driver_name)) as *mut u8));
 };
                                        kfree_sensitive(((q_alg__8) as *const core::ffi::c_void));
                                    } else {
                                        list_add_tail((((&raw mut (*(q_alg__8)).entry)) as *mut list_head), (((&raw mut (*(cp)).alg_list)) as *mut list_head));
                                        { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut ((((*(q_alg__8)).sha_alg).halg).base).cra_driver_name)) as *mut u8));
 };
                                    }
                                }
                            }
                        }
                        if ((*(cp)).ce_support).aes_ccm {
                            q_alg__9 = _qcrypto_aead_alg_alloc(cp, (((&raw mut (_qcrypto_aead_ccm_algo))) as *mut aead_alg));
                            if __kforge_is_err(((q_alg__9) as *const core::ffi::c_void)) {
                                rc = ((__kforge_ptr_err(((q_alg__9) as *const core::ffi::c_void))) as i32);
                                break '__lbl_err;
                            }
                            if ((*(cp)).ce_support).use_sw_aes_ccm_algo {
                                rc = _qcrypto_prefix_alg_cra_name((((&raw mut (((*(q_alg__9)).aead_alg).base).cra_name)) as *mut u8), ((strlen((((((&raw mut (((*(q_alg__9)).aead_alg).base).cra_name)) as *mut u8)) as *const u8))) as u32));
                                if (rc) != 0 {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"The algorithm name %s is too long.\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg__9)).aead_alg).base).cra_name)) as *mut u8));
 };
                                    kfree(((q_alg__9) as *const core::ffi::c_void));
                                    break '__lbl_err;
                                }
                            }
                            rc = crypto_register_aead((((&raw mut (*(q_alg__9)).aead_alg)) as *mut aead_alg));
                            if (rc) != 0 {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s alg registration failed\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg__9)).aead_alg).base).cra_driver_name)) as *mut u8));
 };
                                kfree_sensitive(((q_alg__9) as *const core::ffi::c_void));
                            } else {
                                list_add_tail((((&raw mut (*(q_alg__9)).entry)) as *mut list_head), (((&raw mut (*(cp)).alg_list)) as *mut list_head));
                                { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg__9)).aead_alg).base).cra_driver_name)) as *mut u8));
 };
                            }
                            q_alg__9 = _qcrypto_aead_alg_alloc(cp, (((&raw mut (_qcrypto_aead_rfc4309_ccm_algo))) as *mut aead_alg));
                            if __kforge_is_err(((q_alg__9) as *const core::ffi::c_void)) {
                                rc = ((__kforge_ptr_err(((q_alg__9) as *const core::ffi::c_void))) as i32);
                                break '__lbl_err;
                            }
                            if ((*(cp)).ce_support).use_sw_aes_ccm_algo {
                                rc = _qcrypto_prefix_alg_cra_name((((&raw mut (((*(q_alg__9)).aead_alg).base).cra_name)) as *mut u8), ((strlen((((((&raw mut (((*(q_alg__9)).aead_alg).base).cra_name)) as *mut u8)) as *const u8))) as u32));
                                if (rc) != 0 {
                                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"The algorithm name %s is too long.\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg__9)).aead_alg).base).cra_name)) as *mut u8));
 };
                                    kfree(((q_alg__9) as *const core::ffi::c_void));
                                    break '__lbl_err;
                                }
                            }
                            rc = crypto_register_aead((((&raw mut (*(q_alg__9)).aead_alg)) as *mut aead_alg));
                            if (rc) != 0 {
                                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s alg registration failed\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg__9)).aead_alg).base).cra_driver_name)) as *mut u8));
 };
                                kfree(((q_alg__9) as *const core::ffi::c_void));
                            } else {
                                list_add_tail((((&raw mut (*(q_alg__9)).entry)) as *mut list_head), (((&raw mut (*(cp)).alg_list)) as *mut list_head));
                                { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (((*(q_alg__9)).aead_alg).base).cra_driver_name)) as *mut u8));
 };
                            }
                        }
                        mutex_unlock((((&raw mut (*(cp)).engine_lock)) as *mut mutex));
                        return (0 as i32);
                    } // label: err
                    _qcrypto_remove_engine(pengine);
                    kfree_sensitive(((pqcrypto_req_control) as *const core::ffi::c_void));
                } // label: exit_unlock_mutex
                mutex_unlock((((&raw mut (*(cp)).engine_lock)) as *mut mutex));
            } // label: exit_qce_close
            if !((*(pengine)).qce).is_null() {
                qce_close((*(pengine)).qce);
            }
        } // label: exit_free_pdata
        icc_set_bw((*(pengine)).icc_path, (0 as u32), (0 as u32));
        platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: exit_kzfree
    memset(((pengine) as *mut core::ffi::c_void), (0 as i32), ksize(((((pengine) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
    kfree(((pengine) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 5298
unsafe extern "C" fn _qcrypto_engine_in_use(mut pengine: *mut crypto_engine) -> i32 {
    let mut cp: *mut crypto_priv = (*(pengine)).pcp;
    if ((((((atomic_read((((((&raw mut (*(pengine)).req_count)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32)))) || ((((*(pengine)).req_queue).qlen) != 0))) || ((((*(cp)).req_queue).qlen) != 0)) {
        return (1 as i32);
    }
    return (0 as i32);
}

// source line 5308
unsafe extern "C" fn _qcrypto_do_suspending(mut pengine: *mut crypto_engine) {
    timer_delete_sync((((&raw mut (*(pengine)).bw_reaper_timer)) as *mut timer_list));
    qcrypto_ce_set_bus(pengine, ((0 as i32)) != 0);
}

// source line 5314
unsafe extern "C" fn _qcrypto_suspend(mut pdev: *mut platform_device, mut state: pm_message) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut pengine: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut cp: *mut crypto_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_priv);
    let mut flags: u64 = 0 as u64;
    pengine = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut crypto_engine);
    if (!(!(pengine).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    cp = (*(pengine)).pcp;
    if (!(((*(cp)).ce_support).clk_mgmt_sus_res)) {
        return (0 as i32);
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    match (((*(pengine)).bw_state) as i128) {
        0 => '__kf_sw_1: {
            if (!((*(pengine)).high_bw_req)) {
                (*(pengine)).bw_state = (((4 as i32)) as u32);
            } else {
                ret = ((16 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (_qcrypto_engine_in_use(pengine)) != 0 {
                ret = ((16 as i32)).wrapping_neg();
            } else {
                (*(pengine)).bw_state = (((5 as i32)) as u32);
                spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
                _qcrypto_do_suspending(pengine);
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                (*(pengine)).bw_state = (((4 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((16 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
    if (ret) != 0 {
        return ret;
    }
    if ((qce_pm_table).suspend).is_some() {
        qcrypto_ce_set_bus(pengine, ((1 as i32)) != 0);
        (((qce_pm_table).suspend).unwrap_unchecked())((*(pengine)).qce);
        qcrypto_ce_set_bus(pengine, ((0 as i32)) != 0);
    }
    return (0 as i32);
}

// source line 5371
unsafe extern "C" fn _qcrypto_resume(mut pdev: *mut platform_device) -> i32 {
    let mut pengine: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut cp: *mut crypto_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_priv);
    let mut flags: u64 = 0 as u64;
    let mut ret: i32 = (0 as i32);
    pengine = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut crypto_engine);
    if (!(!(pengine).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    cp = (*(pengine)).pcp;
    if (!(((*(cp)).ce_support).clk_mgmt_sus_res)) {
        return (0 as i32);
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((*(pengine)).bw_state) == ((((4 as i32)) as u32))) {
        spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
        if ((qce_pm_table).resume).is_some() {
            qcrypto_ce_set_bus(pengine, ((1 as i32)) != 0);
            (((qce_pm_table).resume).unwrap_unchecked())((*(pengine)).qce);
            qcrypto_ce_set_bus(pengine, ((0 as i32)) != 0);
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        (*(pengine)).bw_state = (0 as u32);
        { let __lp = ((&raw mut (*(pengine)).active_seq)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (*(pengine)).check_flag = ((0 as i32)) != 0;
        if (((((*(cp)).req_queue).qlen) != 0) || ((((*(pengine)).req_queue).qlen) != 0)) {
            if (!((*(pengine)).high_bw_req)) {
                qcrypto_ce_bw_allocate_req(pengine);
                (*(pengine)).high_bw_req = ((1 as i32)) != 0;
            }
        }
    } else {
        ret = ((16 as i32)).wrapping_neg();
    }
    spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
    return ret;
}

// source line 5428
unsafe extern "C" fn _debug_stats_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut qcrypto: i32 = (*((((*(file)).private_data) as *mut i32)));
    let mut len: i32 = _disp_stats(qcrypto);
    if ((((len) as u64)) <= (count)) {
        rc = ((simple_read_from_buffer(((buf) as *mut core::ffi::c_void), ((len) as u64), ppos, (((((((&raw mut (_debug_read_buf))) as *mut u8)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((len) as u64))) as i32);
    }
    return ((rc) as i64);
}

// source line 5443
unsafe extern "C" fn _debug_stats_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut flags: u64 = 0 as u64;
    let mut cp: *mut crypto_priv = (((&raw mut (qcrypto_dev))) as *mut crypto_priv);
    let mut pe: *mut crypto_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    let mut i: i32 = 0 as i32;
    memset((((((((&raw mut (_qcrypto_stat))) as *mut crypto_stat)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (264u64));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cp)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        pe = { {
}
((((((((*((((&raw mut (*(cp)).engine_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut crypto_engine = { {
}
(((((((((*(pe)).elist).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut crypto_engine) }; pe = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(pe)).elist)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cp)).engine_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (*(pe)).total_req = (0 as u64);
            (*(pe)).err_req = (0 as u64);
            qce_clear_driver_stats((*(pe)).qce);
            (*(pe)).max_req_used = (0 as u32);
        }
    }
    (*(cp)).max_qlen = (0 as u32);
    (*(cp)).resp_start = (0 as u32);
    (*(cp)).resp_stop = (0 as u32);
    (*(cp)).no_avail = (0 as u32);
    (*(cp)).max_resp_qlen = (0 as u32);
    (*(cp)).queue_work_eng3 = (0 as u32);
    (*(cp)).queue_work_not_eng3 = (0 as u32);
    (*(cp)).queue_work_not_eng3_nz = (0 as u32);
    (*(cp)).max_reorder_cnt = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut (*(cp)).cpu_req)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(cp)).lock)) as *mut spinlock), flags);
    return ((count) as i64);
}

// source line 5480
unsafe extern "C" fn _qcrypto_debug_init() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut name: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut dent: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_err: {
        _debug_dent = debugfs_create_dir(((b"qcrypto\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if __kforge_is_err(((_debug_dent) as *const core::ffi::c_void)) {
            (0 as i32);
            return ((__kforge_ptr_err(((_debug_dent) as *const core::ffi::c_void))) as i32);
        }
        snprintf((((&raw mut (name))) as *mut u8), (((15 as i32)) as u64), ((b"stats-%d\0".as_ptr()) as *const u8), (1 as i32));
        _debug_qcrypto = (0 as i32);
        dent = debugfs_create_file_full((((((&raw mut (name))) as *mut u8)) as *const u8), (((420 as i32)) as u16), _debug_dent, (((((&raw mut (_debug_qcrypto))) as *mut i32)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_debug_stats_ops))) as *const file_operations));
        if ((dent) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry))) {
            (0 as i32);
            rc = ((__kforge_ptr_err(((dent) as *const core::ffi::c_void))) as i32);
            break '__lbl_err;
        }
        return (0 as i32);
    } // label: err
    debugfs_remove(_debug_dent);
    return rc;
    0 as i32
}

// source line 5509
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn _qcrypto_init() -> i32 {
    let mut pcp: *mut crypto_priv = (((&raw mut (qcrypto_dev))) as *mut crypto_priv);
    _qcrypto_debug_init();
    INIT_LIST_HEAD((((&raw mut (*(pcp)).alg_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(pcp)).engine_list)) as *mut list_head));
    init_llist_head((((&raw mut (*(pcp)).ordered_resp_list)) as *mut llist_head));
    {
        spinlock_check((((&raw mut (*(pcp)).lock)) as *mut spinlock));
        (*((((&raw mut (*(pcp)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(pcp)).engine_lock)) as *mut mutex), ((b"&pcp->engine_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(pcp)).resp_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"qcrypto_seq_response_wq\0".as_ptr()) as *const u8), (((312 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"qcrypto_seq_response_wq\0".as_ptr()) as *const u8), (((312 as i32)) as u32), (1 as i32));
}
_res } };
    if (!(!((*(pcp)).resp_wq).is_null())) {
        { {
}
_printk(((b"\x013Error allocating workqueue\n\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(pcp)).resp_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(pcp)).resp_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(pcp)).resp_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(pcp)).resp_work)) as *mut work_struct))).func = Some(seq_response);
        }
    }
    (*(pcp)).total_units = (0 as i32);
    (*(pcp)).next_engine = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    (*(pcp)).scheduled_eng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_engine);
    (*(pcp)).ce_req_proc_sts = (((1 as i32)) as u32);
    crypto_init_queue((((&raw mut (*(pcp)).req_queue)) as *mut crypto_queue), (((768 as i32)) as u32));
    return __platform_driver_register((((&raw mut (__qcrypto))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"qcrypto_msm_dlkm\0".as_ptr()) as *const u8));
}

// source line 5534
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn _qcrypto_exit() {
    (0 as i32);
    debugfs_remove(_debug_dent);
    platform_driver_unregister((((&raw mut (__qcrypto))) as *mut platform_driver));
}

