/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_cp_parser */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_cp_parser.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_pm4types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_snapshot.h"

int __kabi_wrap_msm_kgsl_adreno_cmd_is_ib(struct adreno_device * __kf_p0, unsigned int __kf_p1) {
    return (adreno_cmd_is_ib)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_adreno_ib_init_ib_obj(uint64_t __kf_p0, uint64_t __kf_p1, int __kf_p2, struct kgsl_mem_entry * __kf_p3, struct adreno_ib_object * __kf_p4) {
    (adreno_ib_init_ib_obj)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

uint __kabi_wrap_msm_kgsl_pm4_calc_odd_parity_bit(uint __kf_p0) {
    return (pm4_calc_odd_parity_bit)(__kf_p0);
}

/* TU adreno_cp_parser | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
