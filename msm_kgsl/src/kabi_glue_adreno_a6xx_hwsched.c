/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_a6xx_hwsched */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/component.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interconnect.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_a6xx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_a6xx_hwsched.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_snapshot.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_bus.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"

int __kabi_wrap_msm_kgsl_hfi_get_minidump_string(u32 __kf_p0, char * __kf_p1, size_t __kf_p2, u32 * __kf_p3) {
    return (hfi_get_minidump_string)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t30_trace_kgsl_active_count(struct kgsl_device * __kf_p0, unsigned long __kf_p1) {
    (trace_kgsl_active_count)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t30_trace_kgsl_buslevel(struct kgsl_device * __kf_p0, u32 __kf_p1, u32 __kf_p2, u32 __kf_p3) {
    (trace_kgsl_buslevel)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_asm_msm_kgsl_adreno_a6xx_hwsched_96(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a6xx_hwsched.c\"; .popsection; .long 14472b - .; .short 743; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_a6xx_hwsched_97(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a6xx_hwsched.c\"; .popsection; .long 14472b - .; .short 960; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_a6xx_hwsched_98(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a6xx_hwsched.c\"; .popsection; .long 14472b - .; .short 1020; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU adreno_a6xx_hwsched | 3 static-inline wrappers | 3 asm helpers | tracepoints=false */
