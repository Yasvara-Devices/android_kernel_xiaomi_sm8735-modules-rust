/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qcrypto_msm_dlkm::qcrypto */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/mod_devicetable.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cpu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-mapping.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dmapool.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/crypto.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/rtnetlink.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interconnect.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/crypto-qti/qcrypto.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/crypto-qti/qcom_crypto_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/ctr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/des.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/aes.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/sha1.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/algapi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/authenc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/scatterwalk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/internal/skcipher.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/internal/hash.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/internal/aead.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/crypto-qti/fips_status.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/crypto-qti/qce.h"

void __kabi_wrap_qcrypto_msm_dlkm_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

unsigned long __kabi_wrap_qcrypto_msm_dlkm___arch_xchg_mb(unsigned long __kf_p0, volatile void * __kf_p1, int __kf_p2) {
    return (__arch_xchg_mb)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_qcrypto_msm_dlkm___cmpxchg_mb(volatile void * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2, int __kf_p3) {
    return (__cmpxchg_mb)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

struct crypto_ahash * __kabi_wrap_qcrypto_msm_dlkm___crypto_ahash_cast(struct crypto_tfm * __kf_p0) {
    return (__crypto_ahash_cast)(__kf_p0);
}

__u16 __kabi_wrap_qcrypto_msm_dlkm___fswab16(__u16 __kf_p0) {
    return (__fswab16)(__kf_p0);
}

__u32 __kabi_wrap_qcrypto_msm_dlkm___fswab32(__u32 __kf_p0) {
    return (__fswab32)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qcrypto_msm_dlkm___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qcrypto_msm_dlkm__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_qcrypto_msm_dlkm__kmalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kmalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qcrypto_msm_dlkm__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qcrypto_msm_dlkm_aead_request_ctx(struct aead_request * __kf_p0) {
    return (aead_request_ctx)(__kf_p0);
}

struct ahash_request * __kabi_wrap_qcrypto_msm_dlkm_ahash_request_alloc_noprof(struct crypto_ahash * __kf_p0, gfp_t __kf_p1) {
    return (ahash_request_alloc_noprof)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qcrypto_msm_dlkm_ahash_request_ctx(struct ahash_request * __kf_p0) {
    return (ahash_request_ctx)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_ahash_request_set_callback(struct ahash_request * __kf_p0, u32 __kf_p1, void (*__kf_p2)(void *, int), void * __kf_p3) {
    (ahash_request_set_callback)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qcrypto_msm_dlkm_ahash_request_set_crypt(struct ahash_request * __kf_p0, struct scatterlist * __kf_p1, u8 * __kf_p2, unsigned int __kf_p3) {
    (ahash_request_set_crypt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qcrypto_msm_dlkm_atomic_dec(atomic_t * __kf_p0) {
    (atomic_dec)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_atomic_inc(atomic_t * __kf_p0) {
    (atomic_inc)(__kf_p0);
}

int __kabi_wrap_qcrypto_msm_dlkm_atomic_inc_return(atomic_t * __kf_p0) {
    return (atomic_inc_return)(__kf_p0);
}

int __kabi_wrap_qcrypto_msm_dlkm_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

struct aead_alg * __kabi_wrap_qcrypto_msm_dlkm_crypto_aead_alg(struct crypto_aead * __kf_p0) {
    return (crypto_aead_alg)(__kf_p0);
}

unsigned int __kabi_wrap_qcrypto_msm_dlkm_crypto_aead_authsize(struct crypto_aead * __kf_p0) {
    return (crypto_aead_authsize)(__kf_p0);
}

void * __kabi_wrap_qcrypto_msm_dlkm_crypto_aead_ctx(struct crypto_aead * __kf_p0) {
    return (crypto_aead_ctx)(__kf_p0);
}

unsigned int __kabi_wrap_qcrypto_msm_dlkm_crypto_aead_ivsize(struct crypto_aead * __kf_p0) {
    return (crypto_aead_ivsize)(__kf_p0);
}

struct crypto_aead * __kabi_wrap_qcrypto_msm_dlkm_crypto_aead_reqtfm(struct aead_request * __kf_p0) {
    return (crypto_aead_reqtfm)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_crypto_aead_set_reqsize(struct crypto_aead * __kf_p0, unsigned int __kf_p1) {
    (crypto_aead_set_reqsize)(__kf_p0, __kf_p1);
}

struct crypto_tfm * __kabi_wrap_qcrypto_msm_dlkm_crypto_aead_tfm(struct crypto_aead * __kf_p0) {
    return (crypto_aead_tfm)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_crypto_ahash_clear_flags(struct crypto_ahash * __kf_p0, u32 __kf_p1) {
    (crypto_ahash_clear_flags)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_qcrypto_msm_dlkm_crypto_ahash_digestsize(struct crypto_ahash * __kf_p0) {
    return (crypto_ahash_digestsize)(__kf_p0);
}

struct crypto_ahash * __kabi_wrap_qcrypto_msm_dlkm_crypto_ahash_reqtfm(struct ahash_request * __kf_p0) {
    return (crypto_ahash_reqtfm)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_crypto_ahash_set_reqsize(struct crypto_ahash * __kf_p0, unsigned int __kf_p1) {
    (crypto_ahash_set_reqsize)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qcrypto_msm_dlkm_crypto_free_ahash(struct crypto_ahash * __kf_p0) {
    (crypto_free_ahash)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_crypto_free_sync_skcipher(struct crypto_sync_skcipher * __kf_p0) {
    (crypto_free_sync_skcipher)(__kf_p0);
}

struct crypto_async_request * __kabi_wrap_qcrypto_msm_dlkm_crypto_get_backlog(struct crypto_queue * __kf_p0) {
    return (crypto_get_backlog)(__kf_p0);
}

struct hash_alg_common * __kabi_wrap_qcrypto_msm_dlkm_crypto_hash_alg_common(struct crypto_ahash * __kf_p0) {
    return (crypto_hash_alg_common)(__kf_p0);
}

struct skcipher_alg * __kabi_wrap_qcrypto_msm_dlkm_crypto_skcipher_alg(struct crypto_skcipher * __kf_p0) {
    return (crypto_skcipher_alg)(__kf_p0);
}

void * __kabi_wrap_qcrypto_msm_dlkm_crypto_skcipher_ctx(struct crypto_skcipher * __kf_p0) {
    return (crypto_skcipher_ctx)(__kf_p0);
}

u32 __kabi_wrap_qcrypto_msm_dlkm_crypto_skcipher_get_flags(struct crypto_skcipher * __kf_p0) {
    return (crypto_skcipher_get_flags)(__kf_p0);
}

unsigned int __kabi_wrap_qcrypto_msm_dlkm_crypto_skcipher_ivsize(struct crypto_skcipher * __kf_p0) {
    return (crypto_skcipher_ivsize)(__kf_p0);
}

struct crypto_skcipher * __kabi_wrap_qcrypto_msm_dlkm_crypto_skcipher_reqtfm(struct skcipher_request * __kf_p0) {
    return (crypto_skcipher_reqtfm)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_crypto_skcipher_set_reqsize(struct crypto_skcipher * __kf_p0, unsigned int __kf_p1) {
    (crypto_skcipher_set_reqsize)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qcrypto_msm_dlkm_crypto_sync_skcipher_clear_flags(struct crypto_sync_skcipher * __kf_p0, u32 __kf_p1) {
    (crypto_sync_skcipher_clear_flags)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qcrypto_msm_dlkm_crypto_sync_skcipher_set_flags(struct crypto_sync_skcipher * __kf_p0, u32 __kf_p1) {
    (crypto_sync_skcipher_set_flags)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qcrypto_msm_dlkm_crypto_sync_skcipher_setkey(struct crypto_sync_skcipher * __kf_p0, const u8 * __kf_p1, unsigned int __kf_p2) {
    return (crypto_sync_skcipher_setkey)(__kf_p0, __kf_p1, __kf_p2);
}

struct crypto_tfm * __kabi_wrap_qcrypto_msm_dlkm_crypto_sync_skcipher_tfm(struct crypto_sync_skcipher * __kf_p0) {
    return (crypto_sync_skcipher_tfm)(__kf_p0);
}

const char * __kabi_wrap_qcrypto_msm_dlkm_crypto_tfm_alg_name(struct crypto_tfm * __kf_p0) {
    return (crypto_tfm_alg_name)(__kf_p0);
}

u32 __kabi_wrap_qcrypto_msm_dlkm_crypto_tfm_alg_type(struct crypto_tfm * __kf_p0) {
    return (crypto_tfm_alg_type)(__kf_p0);
}

void * __kabi_wrap_qcrypto_msm_dlkm_crypto_tfm_ctx(struct crypto_tfm * __kf_p0) {
    return (crypto_tfm_ctx)(__kf_p0);
}

struct task_struct * __kabi_wrap_qcrypto_msm_dlkm_get_current(void) {
    return (get_current)();
}

void __kabi_wrap_qcrypto_msm_dlkm_init_llist_head(struct llist_head * __kf_p0) {
    (init_llist_head)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_instrument_atomic_read_write(const volatile void * __kf_p0, size_t __kf_p1) {
    (instrument_atomic_read_write)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qcrypto_msm_dlkm_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qcrypto_msm_dlkm_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_qcrypto_msm_dlkm_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

int __kabi_wrap_qcrypto_msm_dlkm_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qcrypto_msm_dlkm_list_is_last(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_last)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qcrypto_msm_dlkm_llist_add(struct llist_node * __kf_p0, struct llist_head * __kf_p1) {
    return (llist_add)(__kf_p0, __kf_p1);
}

struct llist_node * __kabi_wrap_qcrypto_msm_dlkm_llist_del_all(struct llist_head * __kf_p0) {
    return (llist_del_all)(__kf_p0);
}

bool __kabi_wrap_qcrypto_msm_dlkm_llist_empty(const struct llist_head * __kf_p0) {
    return (llist_empty)(__kf_p0);
}

struct llist_node * __kabi_wrap_qcrypto_msm_dlkm_llist_next(struct llist_node * __kf_p0) {
    return (llist_next)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_local_bh_disable(void) {
    (local_bh_disable)();
}

void __kabi_wrap_qcrypto_msm_dlkm_local_bh_enable(void) {
    (local_bh_enable)();
}

bool __kabi_wrap_qcrypto_msm_dlkm_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

unsigned long __kabi_wrap_qcrypto_msm_dlkm_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

void * __kabi_wrap_qcrypto_msm_dlkm_platform_get_drvdata(const struct platform_device * __kf_p0) {
    return (platform_get_drvdata)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_platform_set_drvdata(struct platform_device * __kf_p0, void * __kf_p1) {
    (platform_set_drvdata)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qcrypto_msm_dlkm_preempt_count(void) {
    return (preempt_count)();
}

void __kabi_wrap_qcrypto_msm_dlkm_reinit_completion(struct completion * __kf_p0) {
    (reinit_completion)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_scatterwalk_map_and_copy(void * __kf_p0, struct scatterlist * __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3, int __kf_p4) {
    (scatterwalk_map_and_copy)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_qcrypto_msm_dlkm_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_sg_chain(struct scatterlist * __kf_p0, unsigned int __kf_p1, struct scatterlist * __kf_p2) {
    (sg_chain)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qcrypto_msm_dlkm_sg_mark_end(struct scatterlist * __kf_p0) {
    (sg_mark_end)(__kf_p0);
}

struct scatterlist * __kabi_wrap_qcrypto_msm_dlkm_sg_next(struct scatterlist * __kf_p0) {
    return (sg_next)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_sg_set_buf(struct scatterlist * __kf_p0, const void * __kf_p1, unsigned int __kf_p2) {
    (sg_set_buf)(__kf_p0, __kf_p1, __kf_p2);
}

struct skcipher_request * __kabi_wrap_qcrypto_msm_dlkm_skcipher_request_alloc_noprof(struct crypto_skcipher * __kf_p0, gfp_t __kf_p1) {
    return (skcipher_request_alloc_noprof)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_qcrypto_msm_dlkm_skcipher_request_ctx(struct skcipher_request * __kf_p0) {
    return (skcipher_request_ctx)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_skcipher_request_free(struct skcipher_request * __kf_p0) {
    (skcipher_request_free)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_skcipher_request_set_callback(struct skcipher_request * __kf_p0, u32 __kf_p1, void (*__kf_p2)(void *, int), void * __kf_p3) {
    (skcipher_request_set_callback)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qcrypto_msm_dlkm_skcipher_request_set_crypt(struct skcipher_request * __kf_p0, struct scatterlist * __kf_p1, struct scatterlist * __kf_p2, unsigned int __kf_p3, void * __kf_p4) {
    (skcipher_request_set_crypt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qcrypto_msm_dlkm_skcipher_request_set_sync_tfm(struct skcipher_request * __kf_p0, struct crypto_sync_skcipher * __kf_p1) {
    (skcipher_request_set_sync_tfm)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qcrypto_msm_dlkm_skcipher_request_zero(struct skcipher_request * __kf_p0) {
    (skcipher_request_zero)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_qcrypto_msm_dlkm_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

void __kabi_wrap_qcrypto_msm_dlkm_t0_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_asm_qcrypto_msm_dlkm_qcrypto_1(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"crypto-qti/qcrypto.c\"; .popsection; .long 14472b - .; .short 2518; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qcrypto_msm_dlkm_qcrypto_2(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"crypto-qti/qcrypto.c\"; .popsection; .long 14472b - .; .short 2546; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qcrypto_msm_dlkm_qcrypto_3(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"crypto-qti/qcrypto.c\"; .popsection; .long 14472b - .; .short 2574; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qcrypto_msm_dlkm_qcrypto_4(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"crypto-qti/qcrypto.c\"; .popsection; .long 14472b - .; .short 2602; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qcrypto_msm_dlkm_qcrypto_5(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"crypto-qti/qcrypto.c\"; .popsection; .long 14472b - .; .short 2674; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qcrypto_msm_dlkm_qcrypto_6(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"crypto-qti/qcrypto.c\"; .popsection; .long 14472b - .; .short 2693; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qcrypto_msm_dlkm_qcrypto_7(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"crypto-qti/qcrypto.c\"; .popsection; .long 14472b - .; .short 2712; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qcrypto_msm_dlkm_qcrypto_8(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"crypto-qti/qcrypto.c\"; .popsection; .long 14472b - .; .short 2731; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qcrypto_msm_dlkm_qcrypto_9(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"crypto-qti/qcrypto.c\"; .popsection; .long 14472b - .; .short 2750; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qcrypto_msm_dlkm_qcrypto_10(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"crypto-qti/qcrypto.c\"; .popsection; .long 14472b - .; .short 2778; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qcrypto_msm_dlkm_qcrypto_11(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"crypto-qti/qcrypto.c\"; .popsection; .long 14472b - .; .short 2806; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qcrypto_msm_dlkm_qcrypto_12(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"crypto-qti/qcrypto.c\"; .popsection; .long 14472b - .; .short 2836; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qcrypto_msm_dlkm_qcrypto_13(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"crypto-qti/qcrypto.c\"; .popsection; .long 14472b - .; .short 2855; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qcrypto_msm_dlkm_qcrypto_14(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"crypto-qti/qcrypto.c\"; .popsection; .long 14472b - .; .short 2874; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qcrypto_msm_dlkm_qcrypto_15(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"crypto-qti/qcrypto.c\"; .popsection; .long 14472b - .; .short 2893; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_qcrypto_msm_dlkm_qcrypto_16(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"crypto-qti/qcrypto.c\"; .popsection; .long 14472b - .; .short 2912; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU qcrypto | 85 static-inline wrappers | 16 asm helpers | tracepoints=false */
