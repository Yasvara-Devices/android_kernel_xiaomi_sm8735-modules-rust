/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_gen8_gmu_snapshot */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_gen8.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_gen8_0_0_snapshot.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_snapshot.h"

u32 __kabi_wrap_msm_kgsl_gen8_get_num_slices(struct adreno_device * __kf_p0) {
    return (gen8_get_num_slices)(__kf_p0);
}

void __kabi_asm_msm_kgsl_adreno_gen8_gmu_snapshot_141(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_gen8_gmu_snapshot.c\"; .popsection; .long 14472b - .; .short 212; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU adreno_gen8_gmu_snapshot | 1 static-inline wrappers | 1 asm helpers | tracepoints=false */
