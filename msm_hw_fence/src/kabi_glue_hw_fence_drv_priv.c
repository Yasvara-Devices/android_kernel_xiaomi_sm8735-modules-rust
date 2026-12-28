/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_hw_fence::hw_fence_drv_priv */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/uaccess.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_address.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mm-drivers/hw_fence/include/hw_fence_drv_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mm-drivers/hw_fence/include/hw_fence_drv_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mm-drivers/hw_fence/include/hw_fence_drv_ipc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mm-drivers/hw_fence/include/hw_fence_drv_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mm-drivers/hw_fence/include/hw_fence_drv_fence.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/synx-kernel/msm/synx/synx_interop.h"

void __kabi_wrap_msm_hw_fence___hash_init(struct hlist_head * __kf_p0, unsigned int __kf_p1) {
    (__hash_init)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_hw_fence___ilog2_u32(u32 __kf_p0) {
    return (__ilog2_u32)(__kf_p0);
}

int __kabi_wrap_msm_hw_fence___ilog2_u64(u64 __kf_p0) {
    return (__ilog2_u64)(__kf_p0);
}

void * __kabi_wrap_msm_hw_fence__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_msm_hw_fence_atomic_add_return(int __kf_p0, atomic_t * __kf_p1) {
    return (atomic_add_return)(__kf_p0, __kf_p1);
}

struct dma_fence * __kabi_wrap_msm_hw_fence_dma_fence_get(struct dma_fence * __kf_p0) {
    return (dma_fence_get)(__kf_p0);
}

bool __kabi_wrap_msm_hw_fence_dma_fence_is_signaled(struct dma_fence * __kf_p0) {
    return (dma_fence_is_signaled)(__kf_p0);
}

void __kabi_wrap_msm_hw_fence_dma_fence_put(struct dma_fence * __kf_p0) {
    (dma_fence_put)(__kf_p0);
}

void __kabi_wrap_msm_hw_fence_dma_fence_set_error(struct dma_fence * __kf_p0, int __kf_p1) {
    (dma_fence_set_error)(__kf_p0, __kf_p1);
}

spinlock_t * __kabi_wrap_msm_hw_fence_dma_fence_spinlock(struct dma_fence * __kf_p0) {
    return (dma_fence_spinlock)(__kf_p0);
}

u32 __kabi_wrap_msm_hw_fence_hash_32(u32 __kf_p0, unsigned int __kf_p1) {
    return (hash_32)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_msm_hw_fence_hash_64_generic(u64 __kf_p0, unsigned int __kf_p1) {
    return (hash_64_generic)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_hw_fence_hash_del(struct hlist_node * __kf_p0) {
    (hash_del)(__kf_p0);
}

bool __kabi_wrap_msm_hw_fence_hash_hashed(struct hlist_node * __kf_p0) {
    return (hash_hashed)(__kf_p0);
}

void __kabi_wrap_msm_hw_fence_hlist_add_head(struct hlist_node * __kf_p0, struct hlist_head * __kf_p1) {
    (hlist_add_head)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_hw_fence_hw_fence_dbg_enable_signaling(struct dma_fence * __kf_p0) {
    return (hw_fence_dbg_enable_signaling)(__kf_p0);
}

const char * __kabi_wrap_msm_hw_fence_hw_fence_dbg_get_driver_name(struct dma_fence * __kf_p0) {
    return (hw_fence_dbg_get_driver_name)(__kf_p0);
}

const char * __kabi_wrap_msm_hw_fence_hw_fence_dbg_get_timeline_name(struct dma_fence * __kf_p0) {
    return (hw_fence_dbg_get_timeline_name)(__kf_p0);
}

void __kabi_wrap_msm_hw_fence_hw_fence_dbg_release(struct dma_fence * __kf_p0) {
    (hw_fence_dbg_release)(__kf_p0);
}

unsigned int __kabi_wrap_msm_hw_fence_kref_read(const struct kref * __kf_p0) {
    return (kref_read)(__kf_p0);
}

u32 __kabi_wrap_msm_hw_fence_readl_relaxed(const volatile void * __kf_p0) {
    return (readl_relaxed)(__kf_p0);
}

void __kabi_wrap_msm_hw_fence_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_msm_hw_fence_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

struct hw_dma_fence * __kabi_wrap_msm_hw_fence_to_hw_dma_fence(struct dma_fence * __kf_p0) {
    return (to_hw_dma_fence)(__kf_p0);
}

void __kabi_wrap_msm_hw_fence_writel_relaxed(u32 __kf_p0, volatile void * __kf_p1) {
    (writel_relaxed)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_hw_fence_writeq_relaxed(u64 __kf_p0, volatile void * __kf_p1) {
    (writeq_relaxed)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_hw_fence_writew_relaxed(u16 __kf_p0, volatile void * __kf_p1) {
    (writew_relaxed)(__kf_p0, __kf_p1);
}

/* TU hw_fence_drv_priv | 27 static-inline wrappers | 0 asm helpers | tracepoints=false */
