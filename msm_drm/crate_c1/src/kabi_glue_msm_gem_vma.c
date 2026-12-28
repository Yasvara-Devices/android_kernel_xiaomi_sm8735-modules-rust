/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c1::msm_gem_vma */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_gem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_mmu.h"

bool __kabi_wrap_msm_drm_c1_drm_mm_node_allocated(const struct drm_mm_node * __kf_p0) {
    return (drm_mm_node_allocated)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_kref_get(struct kref * __kf_p0) {
    (kref_get)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_kref_init(struct kref * __kf_p0) {
    (kref_init)(__kf_p0);
}

int __kabi_wrap_msm_drm_c1_kref_put(struct kref * __kf_p0, void (*__kf_p1)(struct kref *)) {
    return (kref_put)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c1_list_move_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_move_tail)(__kf_p0, __kf_p1);
}

void __kabi_asm_msm_drm_c1_msm_gem_vma_24(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem_vma.c\"; .popsection; .long 14472b - .; .short 70; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_gem_vma_25(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem_vma.c\"; .popsection; .long 14472b - .; .short 81; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU msm_gem_vma | 5 static-inline wrappers | 2 asm helpers | tracepoints=false */
