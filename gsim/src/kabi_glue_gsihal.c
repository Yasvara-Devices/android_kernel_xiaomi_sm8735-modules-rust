/* Auto-generated per-TU Layer-2 Kernel ABI C glue: gsim::gsihal */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/gsi/gsihal/gsihal_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/gsi/gsihal/gsihal_reg.h"

void * __kabi_wrap_gsim__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_gsim_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_asm_gsim_gsihal_46(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"gsi/gsihal/gsihal.c\"; .popsection; .long 14472b - .; .short 25; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU gsihal | 2 static-inline wrappers | 1 asm helpers | tracepoints=false */
