/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::kgsl_timeline */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-fence.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sync_file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_eventlog.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_sharedmem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_timeline.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"

bool __kabi_wrap_msm_kgsl___dma_fence_is_later(struct dma_fence * __kf_p0, u64 __kf_p1, u64 __kf_p2) {
    return (__dma_fence_is_later)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_msm_kgsl_dma_fence_is_signaled_locked(struct dma_fence * __kf_p0) {
    return (dma_fence_is_signaled_locked)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_dma_fence_set_error(struct dma_fence * __kf_p0, int __kf_p1) {
    (dma_fence_set_error)(__kf_p0, __kf_p1);
}

ktime_t __kabi_wrap_msm_kgsl_ktime_set(const s64 __kf_p0, const unsigned long __kf_p1) {
    return (ktime_set)(__kf_p0, __kf_p1);
}

s64 __kabi_wrap_msm_kgsl_ktime_to_ms(const ktime_t __kf_p0) {
    return (ktime_to_ms)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_list_move(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_move)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_spin_lock_irq(spinlock_t * __kf_p0) {
    (spin_lock_irq)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_spin_unlock_irq(spinlock_t * __kf_p0) {
    (spin_unlock_irq)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t13_trace_kgsl_timeline_alloc(u32 __kf_p0, u64 __kf_p1) {
    (trace_kgsl_timeline_alloc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t13_trace_kgsl_timeline_destroy(u32 __kf_p0) {
    (trace_kgsl_timeline_destroy)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t13_trace_kgsl_timeline_fence_alloc(u32 __kf_p0, u64 __kf_p1) {
    (trace_kgsl_timeline_fence_alloc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t13_trace_kgsl_timeline_fence_release(u32 __kf_p0, u64 __kf_p1) {
    (trace_kgsl_timeline_fence_release)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t13_trace_kgsl_timeline_signal(u32 __kf_p0, u64 __kf_p1) {
    (trace_kgsl_timeline_signal)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t13_trace_kgsl_timeline_wait(u32 __kf_p0, s64 __kf_p1, s64 __kf_p2) {
    (trace_kgsl_timeline_wait)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_asm_msm_kgsl_kgsl_timeline_62(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_timeline.c\"; .popsection; .long 14472b - .; .short 103; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_timeline_63(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_timeline.c\"; .popsection; .long 14472b - .; .short 104; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU kgsl_timeline | 14 static-inline wrappers | 2 asm helpers | tracepoints=false */
