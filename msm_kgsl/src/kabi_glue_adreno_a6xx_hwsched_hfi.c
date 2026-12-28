/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_a6xx_hwsched_hfi */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iommu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/msm_performance.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_a6xx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_a6xx_hwsched.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_pm4types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_eventlog.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"

u32 __kabi_wrap_msm_kgsl_adreno_get_level(struct kgsl_context * __kf_p0) {
    return (adreno_get_level)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_gpu_halt(struct adreno_device * __kf_p0) {
    return (adreno_gpu_halt)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_adreno_long_ib_detect(struct adreno_device * __kf_p0) {
    return (adreno_long_ib_detect)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_hfi_get_mem_alloc_desc(void * __kf_p0, struct hfi_mem_alloc_desc * __kf_p1) {
    (hfi_get_mem_alloc_desc)(__kf_p0, __kf_p1);
}

size_t __kabi_wrap_msm_kgsl_size_add(size_t __kf_p0, size_t __kf_p1) {
    return (size_add)(__kf_p0, __kf_p1);
}

size_t __kabi_wrap_msm_kgsl_size_mul(size_t __kf_p0, size_t __kf_p1) {
    return (size_mul)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t31_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t31_trace_adreno_cmdbatch_retired(struct kgsl_context * __kf_p0, struct retire_info * __kf_p1, unsigned int __kf_p2, int __kf_p3, unsigned long __kf_p4) {
    (trace_adreno_cmdbatch_retired)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_msm_kgsl_t31_trace_gmu_event(u32 * __kf_p0) {
    (trace_gmu_event)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t31_trace_kgsl_hfi_send(unsigned int __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2) {
    (trace_kgsl_hfi_send)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_asm_msm_kgsl_adreno_a6xx_hwsched_hfi_99(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a6xx_hwsched_hfi.c\"; .popsection; .long 14472b - .; .short 626; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_a6xx_hwsched_hfi_100(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a6xx_hwsched_hfi.c\"; .popsection; .long 14472b - .; .short 1805; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_a6xx_hwsched_hfi_101(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a6xx_hwsched_hfi.c\"; .popsection; .long 14472b - .; .short 1890; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU adreno_a6xx_hwsched_hfi | 10 static-inline wrappers | 3 asm helpers | tracepoints=false */
