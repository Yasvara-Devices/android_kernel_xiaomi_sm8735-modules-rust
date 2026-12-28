/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c1::msm_prop */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_prop.h"

int __kabi_wrap_msm_drm_c1_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

void __kabi_asm_msm_drm_c1_msm_prop_27(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_prop.c\"; .popsection; .long 14472b - .; .short 81; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU msm_prop | 1 static-inline wrappers | 1 asm helpers | tracepoints=false */
