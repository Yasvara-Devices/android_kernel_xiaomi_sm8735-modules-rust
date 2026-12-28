/* Auto-generated per-TU Layer-2 Kernel ABI C glue: swr_dlkm::regmap_swr */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/soc/soundwire.h"

void * __kabi_wrap_swr_dlkm__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_swr_dlkm_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

struct swr_device * __kabi_wrap_swr_dlkm_to_swr_device(struct device * __kf_p0) {
    return (to_swr_device)(__kf_p0);
}

void __kabi_asm_swr_dlkm_regmap_swr_1(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"soc/regmap-swr.c\"; .popsection; .long 14472b - .; .short 201; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU regmap_swr | 3 static-inline wrappers | 1 asm helpers | tracepoints=false */
