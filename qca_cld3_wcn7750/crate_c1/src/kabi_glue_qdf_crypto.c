/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::qdf_crypto */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_crypto.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/hash.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/aes.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/skcipher.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/aead.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ieee80211.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"

void __kabi_wrap_qca_cld3_wcn7750_c1_aead_request_set_ad(struct aead_request * __kf_p0, unsigned int __kf_p1) {
    (aead_request_set_ad)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_aead_request_set_crypt(struct aead_request * __kf_p0, struct scatterlist * __kf_p1, struct scatterlist * __kf_p2, unsigned int __kf_p3, u8 * __kf_p4) {
    (aead_request_set_crypt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_aead_request_set_tfm(struct aead_request * __kf_p0, struct crypto_aead * __kf_p1) {
    (aead_request_set_tfm)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_aes_zeroize_enckey(struct aes_enckey * __kf_p0) {
    (aes_zeroize_enckey)(__kf_p0);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c1_crypto_aead_reqsize(struct crypto_aead * __kf_p0) {
    return (crypto_aead_reqsize)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_crypto_free_aead(struct crypto_aead * __kf_p0) {
    (crypto_free_aead)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_crypto_free_shash(struct crypto_shash * __kf_p0) {
    (crypto_free_shash)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_crypto_free_skcipher(struct crypto_skcipher * __kf_p0) {
    (crypto_free_skcipher)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_crypto_shash_final(struct shash_desc * __kf_p0, u8 * __kf_p1) {
    return (crypto_shash_final)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_crypto_shash_update(struct shash_desc * __kf_p0, const u8 * __kf_p1, unsigned int __kf_p2) {
    return (crypto_shash_update)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_qca_cld3_wcn7750_c1_sg_set_buf(struct scatterlist * __kf_p0, const void * __kf_p1, unsigned int __kf_p2) {
    (sg_set_buf)(__kf_p0, __kf_p1, __kf_p2);
}

struct skcipher_request * __kabi_wrap_qca_cld3_wcn7750_c1_skcipher_request_alloc_noprof(struct crypto_skcipher * __kf_p0, gfp_t __kf_p1) {
    return (skcipher_request_alloc_noprof)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_skcipher_request_free(struct skcipher_request * __kf_p0) {
    (skcipher_request_free)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_skcipher_request_set_crypt(struct skcipher_request * __kf_p0, struct scatterlist * __kf_p1, struct scatterlist * __kf_p2, unsigned int __kf_p3, void * __kf_p4) {
    (skcipher_request_set_crypt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

/* TU qdf_crypto | 15 static-inline wrappers | 0 asm helpers | tracepoints=false */
