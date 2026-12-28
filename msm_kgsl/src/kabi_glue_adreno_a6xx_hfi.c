/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_a6xx_hfi */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/nvmem-consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_a6xx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"

void __kabi_wrap_msm_kgsl_hfi_update_read_idx(struct hfi_queue_header * __kf_p0, u32 __kf_p1) {
    (hfi_update_read_idx)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_hfi_update_write_idx(volatile u32 * __kf_p0, u32 __kf_p1) {
    (hfi_update_write_idx)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t29_trace_kgsl_hfi_receive(unsigned int __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2) {
    (trace_kgsl_hfi_receive)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_t29_trace_kgsl_hfi_send(unsigned int __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2) {
    (trace_kgsl_hfi_send)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_asm_msm_kgsl_adreno_a6xx_hfi_95(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a6xx_hfi.c\"; .popsection; .long 14472b - .; .short 484; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU adreno_a6xx_hfi | 4 static-inline wrappers | 1 asm helpers | tracepoints=false */
