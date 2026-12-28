/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::kgsl_gmu_core */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iopoll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"

void __kabi_wrap_msm_kgsl_change_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (change_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_cpu_relax(void) {
    (cpu_relax)();
}

struct iommu_domain * __kabi_wrap_msm_kgsl_iommu_paging_domain_alloc(struct device * __kf_p0) {
    return (iommu_paging_domain_alloc)(__kf_p0);
}

ktime_t __kabi_wrap_msm_kgsl_ktime_add_us(const ktime_t __kf_p0, const u64 __kf_p1) {
    return (ktime_add_us)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_of_node_put(struct device_node * __kf_p0) {
    (of_node_put)(__kf_p0);
}

u32 __kabi_wrap_msm_kgsl_readl(const volatile void * __kf_p0) {
    return (readl)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_writel(u32 __kf_p0, volatile void * __kf_p1) {
    (writel)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t5_trace_adreno_ext_hw_fence_signal(u64 __kf_p0, u64 __kf_p1, u32 __kf_p2, u64 __kf_p3) {
    (trace_adreno_ext_hw_fence_signal)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t5_trace_adreno_preempt_done(u32 __kf_p0, u32 __kf_p1, u32 __kf_p2, u64 __kf_p3) {
    (trace_adreno_preempt_done)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t5_trace_adreno_preempt_trigger(u32 __kf_p0, u32 __kf_p1, u32 __kf_p2, u64 __kf_p3) {
    (trace_adreno_preempt_trigger)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t5_trace_adreno_syncobj_retired(u32 __kf_p0, u32 __kf_p1, u64 __kf_p2) {
    (trace_adreno_syncobj_retired)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_t5_trace_kgsl_msg(const char * __kf_p0) {
    (trace_kgsl_msg)(__kf_p0);
}

void __kabi_asm_msm_kgsl_kgsl_gmu_core_11(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_gmu_core.c\"; .popsection; .long 14472b - .; .short 286; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_gmu_core_12(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_gmu_core.c\"; .popsection; .long 14472b - .; .short 289; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_gmu_core_13(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_gmu_core.c\"; .popsection; .long 14472b - .; .short 310; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU kgsl_gmu_core | 12 static-inline wrappers | 3 asm helpers | tracepoints=false */
