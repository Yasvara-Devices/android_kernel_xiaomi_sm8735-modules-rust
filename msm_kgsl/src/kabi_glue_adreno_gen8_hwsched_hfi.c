/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_gen8_hwsched_hfi */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iommu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/msm_performance.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_gen8.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_gen8_hwsched.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_pm4types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_eventlog.h"

void __kabi_wrap_msm_kgsl_t57_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t57_trace_adreno_cmdbatch_retired(struct kgsl_context * __kf_p0, struct retire_info * __kf_p1, unsigned int __kf_p2, int __kf_p3, unsigned long __kf_p4) {
    (trace_adreno_cmdbatch_retired)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_msm_kgsl_t57_trace_adreno_hw_fence_query(u64 __kf_p0, u64 __kf_p1, u32 __kf_p2, const char * __kf_p3, const char * __kf_p4) {
    (trace_adreno_hw_fence_query)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_msm_kgsl_t57_trace_adreno_input_hw_fence(u32 __kf_p0, u64 __kf_p1, u64 __kf_p2, u64 __kf_p3, const char * __kf_p4) {
    (trace_adreno_input_hw_fence)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_msm_kgsl_t57_trace_adreno_syncobj_query(u32 __kf_p0, u32 __kf_p1, uint64_t __kf_p2) {
    (trace_adreno_syncobj_query)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_t57_trace_adreno_syncobj_query_reply(u32 __kf_p0, u32 __kf_p1, uint64_t __kf_p2) {
    (trace_adreno_syncobj_query_reply)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_t57_trace_gmu_event(u32 * __kf_p0) {
    (trace_gmu_event)(__kf_p0);
}

void __kabi_asm_msm_kgsl_adreno_gen8_hwsched_hfi_147(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_gen8_hwsched_hfi.c\"; .popsection; .long 14472b - .; .short 1299; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_gen8_hwsched_hfi_148(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_gen8_hwsched_hfi.c\"; .popsection; .long 14472b - .; .short 2847; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_gen8_hwsched_hfi_149(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_gen8_hwsched_hfi.c\"; .popsection; .long 14472b - .; .short 3066; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_gen8_hwsched_hfi_150(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_gen8_hwsched_hfi.c\"; .popsection; .long 14472b - .; .short 3410; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_gen8_hwsched_hfi_151(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_gen8_hwsched_hfi.c\"; .popsection; .long 14472b - .; .short 3510; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU adreno_gen8_hwsched_hfi | 7 static-inline wrappers | 5 asm helpers | tracepoints=false */
