/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qce50_dlkm::qce50 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/mod_devicetable.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-mapping.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/crypto.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/hash.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/crypto/sha1.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/socinfo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iommu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/crypto-qti/qcrypto.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/crypto-qti/qce.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/crypto-qti/qce50.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/crypto-qti/qcryptohw_50.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/crypto-qti/qce_ota.h"

unsigned long __kabi_wrap_qce50_dlkm___cmpxchg_mb(volatile void * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2, int __kf_p3) {
    return (__cmpxchg_mb)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

__u32 __kabi_wrap_qce50_dlkm___fswab32(__u32 __kf_p0) {
    return (__fswab32)(__kf_p0);
}

void * __kabi_wrap_qce50_dlkm__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qce50_dlkm_arch_local_irq_restore(unsigned long __kf_p0) {
    (arch_local_irq_restore)(__kf_p0);
}

unsigned long __kabi_wrap_qce50_dlkm_arch_local_irq_save(void) {
    return (arch_local_irq_save)();
}

void __kabi_wrap_qce50_dlkm_atomic_dec(atomic_t * __kf_p0) {
    (atomic_dec)(__kf_p0);
}

void __kabi_wrap_qce50_dlkm_atomic_inc(atomic_t * __kf_p0) {
    (atomic_inc)(__kf_p0);
}

int __kabi_wrap_qce50_dlkm_atomic_inc_return(atomic_t * __kf_p0) {
    return (atomic_inc_return)(__kf_p0);
}

int __kabi_wrap_qce50_dlkm_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_qce50_dlkm_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qce50_dlkm_atomic_xchg(atomic_t * __kf_p0, int __kf_p1) {
    return (atomic_xchg)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qce50_dlkm_clk_disable_unprepare(struct clk * __kf_p0) {
    (clk_disable_unprepare)(__kf_p0);
}

int __kabi_wrap_qce50_dlkm_clk_prepare_enable(struct clk * __kf_p0) {
    return (clk_prepare_enable)(__kf_p0);
}

unsigned int __kabi_wrap_qce50_dlkm_crypto_aead_ivsize(struct crypto_aead * __kf_p0) {
    return (crypto_aead_ivsize)(__kf_p0);
}

struct crypto_aead * __kabi_wrap_qce50_dlkm_crypto_aead_reqtfm(struct aead_request * __kf_p0) {
    return (crypto_aead_reqtfm)(__kf_p0);
}

void * __kabi_wrap_qce50_dlkm_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qce50_dlkm_dma_alloc_coherent(struct device * __kf_p0, size_t __kf_p1, dma_addr_t * __kf_p2, gfp_t __kf_p3) {
    return (dma_alloc_coherent)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qce50_dlkm_dma_free_coherent(struct device * __kf_p0, size_t __kf_p1, void * __kf_p2, dma_addr_t __kf_p3) {
    (dma_free_coherent)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qce50_dlkm_dma_set_max_seg_size(struct device * __kf_p0, unsigned int __kf_p1) {
    (dma_set_max_seg_size)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qce50_dlkm_dma_set_seg_boundary(struct device * __kf_p0, unsigned long __kf_p1) {
    (dma_set_seg_boundary)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qce50_dlkm_dma_unmap_single_attrs(struct device * __kf_p0, dma_addr_t __kf_p1, size_t __kf_p2, enum dma_data_direction __kf_p3, unsigned long __kf_p4) {
    (dma_unmap_single_attrs)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qce50_dlkm_instrument_atomic_read_write(const volatile void * __kf_p0, size_t __kf_p1) {
    (instrument_atomic_read_write)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qce50_dlkm_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qce50_dlkm_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_qce50_dlkm_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qce50_dlkm_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_qce50_dlkm_ndelay(unsigned long __kf_p0) {
    (ndelay)(__kf_p0);
}

int __kabi_wrap_qce50_dlkm_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

u32 __kabi_wrap_qce50_dlkm_readl_relaxed(const volatile void * __kf_p0) {
    return (readl_relaxed)(__kf_p0);
}

resource_size_t __kabi_wrap_qce50_dlkm_resource_size(const struct resource * __kf_p0) {
    return (resource_size)(__kf_p0);
}

struct scatterlist * __kabi_wrap_qce50_dlkm_sg_next(struct scatterlist * __kf_p0) {
    return (sg_next)(__kf_p0);
}

void * __kabi_wrap_qce50_dlkm_sg_virt(struct scatterlist * __kf_p0) {
    return (sg_virt)(__kf_p0);
}

void __kabi_wrap_qce50_dlkm_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

phys_addr_t __kabi_wrap_qce50_dlkm_virt_to_phys(const volatile void * __kf_p0) {
    return (virt_to_phys)(__kf_p0);
}

void __kabi_wrap_qce50_dlkm_writel(u32 __kf_p0, volatile void * __kf_p1) {
    (writel)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qce50_dlkm_writel_relaxed(u32 __kf_p0, volatile void * __kf_p1) {
    (writel_relaxed)(__kf_p0, __kf_p1);
}

dma_addr_t __kabi_wrap_qce50_dlkm_t0_dma_map_single_attrs(struct device * __kf_p0, void * __kf_p1, size_t __kf_p2, enum dma_data_direction __kf_p3, unsigned long __kf_p4) {
    return (dma_map_single_attrs)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

/* TU qce50 | 37 static-inline wrappers | 0 asm helpers | tracepoints=false */
