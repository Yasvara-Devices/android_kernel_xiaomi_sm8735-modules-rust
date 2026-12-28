/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::kgsl_drawobj */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-fence-array.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_drawctxt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_compat.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_eventlog.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_timeline.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_util.h"

struct kgsl_drawobj_bind * __kabi_wrap_msm_kgsl_BINDOBJ(struct kgsl_drawobj * __kf_p0) {
    return (BINDOBJ)(__kf_p0);
}

struct kgsl_drawobj_timeline * __kabi_wrap_msm_kgsl_TIMELINEOBJ(struct kgsl_drawobj * __kf_p0) {
    return (TIMELINEOBJ)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_bitmap_empty(const unsigned long * __kf_p0, unsigned int __kf_p1) {
    return (bitmap_empty)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_clear_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (clear_bit)(__kf_p0, __kf_p1);
}

struct dma_fence * __kabi_wrap_msm_kgsl_dma_fence_get(struct dma_fence * __kf_p0) {
    return (dma_fence_get)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_dma_fence_is_signaled(struct dma_fence * __kf_p0) {
    return (dma_fence_is_signaled)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_dma_fence_put(struct dma_fence * __kf_p0) {
    (dma_fence_put)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_generic___test_and_set_bit(unsigned long __kf_p0, volatile unsigned long * __kf_p1) {
    return (generic___test_and_set_bit)(__kf_p0, __kf_p1);
}

struct kgsl_context * __kabi_wrap_msm_kgsl_kgsl_context_get(struct kgsl_device * __kf_p0, uint32_t __kf_p1) {
    return (kgsl_context_get)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_kgsl_kgsl_drawobj_event_pending(struct kgsl_drawobj_sync * __kf_p0, unsigned int __kf_p1) {
    return (kgsl_drawobj_event_pending)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_kgsl_kgsl_drawobj_events_pending(struct kgsl_drawobj_sync * __kf_p0) {
    return (kgsl_drawobj_events_pending)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_drawobj_put(struct kgsl_drawobj * __kf_p0) {
    (kgsl_drawobj_put)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_kgsl_gpuaddr_in_memdesc(const struct kgsl_memdesc * __kf_p0, uint64_t __kf_p1, uint64_t __kf_p2) {
    return (kgsl_gpuaddr_in_memdesc)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_kgsl_sharedmem_put_bind_op(struct kgsl_sharedmem_bind_op * __kf_p0) {
    (kgsl_sharedmem_put_bind_op)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_timeline_put(struct kgsl_timeline * __kf_p0) {
    (kgsl_timeline_put)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (set_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_kgsl_test_and_clear_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    return (test_and_clear_bit)(__kf_p0, __kf_p1);
}

struct dma_fence_array * __kabi_wrap_msm_kgsl_to_dma_fence_array(struct dma_fence * __kf_p0) {
    return (to_dma_fence_array)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t2_trace_kgsl_drawobj_timeline(u32 __kf_p0, u64 __kf_p1) {
    (trace_kgsl_drawobj_timeline)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t2_trace_syncpoint_fence(struct kgsl_drawobj_sync * __kf_p0, char * __kf_p1) {
    (trace_syncpoint_fence)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t2_trace_syncpoint_fence_expire(struct kgsl_drawobj_sync * __kf_p0, char * __kf_p1) {
    (trace_syncpoint_fence_expire)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t2_trace_syncpoint_timestamp(struct kgsl_drawobj_sync * __kf_p0, struct kgsl_context * __kf_p1, unsigned int __kf_p2) {
    (trace_syncpoint_timestamp)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_t2_trace_syncpoint_timestamp_expire(struct kgsl_drawobj_sync * __kf_p0, struct kgsl_context * __kf_p1, unsigned int __kf_p2) {
    (trace_syncpoint_timestamp_expire)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU kgsl_drawobj | 23 static-inline wrappers | 0 asm helpers | tracepoints=false */
