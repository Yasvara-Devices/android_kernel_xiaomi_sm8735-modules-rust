/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c1::msm_gem_prime */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_gem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_mmu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_kms.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qcom-dma-mapping.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/mem-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qti-smmu-proxy-callbacks.h"

void __kabi_wrap_msm_drm_c1_drm_gem_object_get(struct drm_gem_object * __kf_p0) {
    (drm_gem_object_get)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_get_dma_buf(struct dma_buf * __kf_p0) {
    (get_dma_buf)(__kf_p0);
}

void __kabi_asm_msm_drm_c1_msm_gem_prime_23(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_gem_prime.c\"; .popsection; .long 14472b - .; .short 52; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU msm_gem_prime | 2 static-inline wrappers | 1 asm helpers | tracepoints=false */
