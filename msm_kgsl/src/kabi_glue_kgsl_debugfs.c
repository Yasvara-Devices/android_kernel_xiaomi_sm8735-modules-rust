/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::kgsl_debugfs */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_pool.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_sharedmem.h"

void __kabi_wrap_msm_kgsl___simple_attr_check_format(const char * __kf_p0, ...) {
    (__simple_attr_check_format)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_kgsl_pool_page_count_get(void * __kf_p0, u64 * __kf_p1) {
    return (kgsl_pool_page_count_get)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_kgsl_kgsl_pool_reserved_get(void * __kf_p0, u64 * __kf_p1) {
    return (kgsl_pool_reserved_get)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_kgsl_kgsl_pool_size_total(void) {
    return (kgsl_pool_size_total)();
}

void __kabi_asm_msm_kgsl_kgsl_debugfs_66(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_debugfs.c\"; .popsection; .long 14472b - .; .short 106; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_debugfs_67(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_debugfs.c\"; .popsection; .long 14472b - .; .short 115; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_debugfs_68(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_debugfs.c\"; .popsection; .long 14472b - .; .short 121; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_debugfs_69(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_debugfs.c\"; .popsection; .long 14472b - .; .short 414; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_debugfs_70(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_debugfs.c\"; .popsection; .long 14472b - .; .short 423; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_debugfs_71(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_debugfs.c\"; .popsection; .long 14472b - .; .short 453; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU kgsl_debugfs | 4 static-inline wrappers | 6 asm helpers | tracepoints=false */
