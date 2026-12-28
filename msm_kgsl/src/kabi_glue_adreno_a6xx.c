/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_a6xx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk/qcom.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_fdt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/llcc-qcom.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/of_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_a6xx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_a6xx_hwsched.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_pm4types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"

void __kabi_wrap_msm_kgsl_a6xx_coresight_init(struct adreno_device * __kf_p0) {
    (a6xx_coresight_init)(__kf_p0);
}

u32 __kabi_wrap_msm_kgsl_adreno_coresight_patch_pwrup_reglist(struct adreno_device * __kf_p0, u32 * __kf_p1) {
    return (adreno_coresight_patch_pwrup_reglist)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_kgsl_adreno_is_a610_family(struct adreno_device * __kf_p0) {
    return (adreno_is_a610_family)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a611(struct adreno_device * __kf_p0) {
    return (adreno_is_a611)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a612(struct adreno_device * __kf_p0) {
    return (adreno_is_a612)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a612_family(struct adreno_device * __kf_p0) {
    return (adreno_is_a612_family)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a615_family(struct adreno_device * __kf_p0) {
    return (adreno_is_a615_family)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a619_holi(struct adreno_device * __kf_p0) {
    return (adreno_is_a619_holi)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a620(struct adreno_device * __kf_p0) {
    return (adreno_is_a620)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a621(struct adreno_device * __kf_p0) {
    return (adreno_is_a621)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a635(struct adreno_device * __kf_p0) {
    return (adreno_is_a635)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a640(struct adreno_device * __kf_p0) {
    return (adreno_is_a640)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a650_family(struct adreno_device * __kf_p0) {
    return (adreno_is_a650_family)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a660(struct adreno_device * __kf_p0) {
    return (adreno_is_a660)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a660_shima(struct adreno_device * __kf_p0) {
    return (adreno_is_a660_shima)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a662(struct adreno_device * __kf_p0) {
    return (adreno_is_a662)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a663(struct adreno_device * __kf_p0) {
    return (adreno_is_a663)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a680(struct adreno_device * __kf_p0) {
    return (adreno_is_a680)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a702(struct adreno_device * __kf_p0) {
    return (adreno_is_a702)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_gen6_3_26_0(struct adreno_device * __kf_p0) {
    return (adreno_is_gen6_3_26_0)(__kf_p0);
}

s64 __kabi_wrap_msm_kgsl_div_s64(s64 __kf_p0, s32 __kf_p1) {
    return (div_s64)(__kf_p0, __kf_p1);
}

const struct adreno_a6xx_core * __kabi_wrap_msm_kgsl_to_a6xx_core(struct adreno_device * __kf_p0) {
    return (to_a6xx_core)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t26_trace_adreno_ifpc_count(unsigned int __kf_p0) {
    (trace_adreno_ifpc_count)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t26_trace_kgsl_a5xx_irq_status(struct adreno_device * __kf_p0, unsigned int __kf_p1) {
    (trace_kgsl_a5xx_irq_status)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t26_trace_kgsl_bcl_clock_throttling(int __kf_p0, int __kf_p1, int __kf_p2) {
    (trace_kgsl_bcl_clock_throttling)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_t26_trace_kgsl_clock_throttling(int __kf_p0, int __kf_p1, int __kf_p2, int __kf_p3, int64_t __kf_p4) {
    (trace_kgsl_clock_throttling)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_asm_msm_kgsl_adreno_a6xx_86(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a6xx.c\"; .popsection; .long 14472b - .; .short 736; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU adreno_a6xx | 26 static-inline wrappers | 1 asm helpers | tracepoints=false */
