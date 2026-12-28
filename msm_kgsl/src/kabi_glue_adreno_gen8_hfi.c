/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_gen8_hfi */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/nvmem-consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_gen8.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"

void __kabi_wrap_msm_kgsl_t55_trace_kgsl_hfi_receive(unsigned int __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2) {
    (trace_kgsl_hfi_receive)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_t55_trace_kgsl_hfi_send(unsigned int __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2) {
    (trace_kgsl_hfi_send)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_asm_msm_kgsl_adreno_gen8_hfi_142(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_gen8_hfi.c\"; .popsection; .long 14472b - .; .short 504; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU adreno_gen8_hfi | 2 static-inline wrappers | 1 asm helpers | tracepoints=false */
