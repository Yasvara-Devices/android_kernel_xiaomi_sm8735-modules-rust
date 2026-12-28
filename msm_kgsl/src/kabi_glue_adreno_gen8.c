/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_gen8 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_fdt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/regulator/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/llcc-qcom.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/of_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_gen8.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_gen8_hwsched.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_pm4types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"

void __kabi_wrap_msm_kgsl___preempt_count_add(int __kf_p0) {
    (__preempt_count_add)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl___preempt_count_dec_and_test(void) {
    return (__preempt_count_dec_and_test)();
}

int __kabi_wrap_msm_kgsl_adreno_is_gen8_0_x_family(struct adreno_device * __kf_p0) {
    return (adreno_is_gen8_0_x_family)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_gen8_3_0(struct adreno_device * __kf_p0) {
    return (adreno_is_gen8_3_0)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_gen8_coresight_init(struct adreno_device * __kf_p0) {
    (gen8_coresight_init)(__kf_p0);
}

const struct adreno_gen8_core * __kabi_wrap_msm_kgsl_to_gen8_core(struct adreno_device * __kf_p0) {
    return (to_gen8_core)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t52_trace_adreno_gpu_fault(unsigned int __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3, unsigned int __kf_p4, u64 __kf_p5, unsigned int __kf_p6, u64 __kf_p7, unsigned int __kf_p8, int __kf_p9) {
    (trace_adreno_gpu_fault)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7, __kf_p8, __kf_p9);
}

void __kabi_wrap_msm_kgsl_t52_trace_adreno_ifpc_count(unsigned int __kf_p0) {
    (trace_adreno_ifpc_count)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t52_trace_kgsl_bcl_clock_throttling(int __kf_p0, int __kf_p1, int __kf_p2) {
    (trace_kgsl_bcl_clock_throttling)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_t52_trace_kgsl_gen8_irq_status(struct adreno_device * __kf_p0, u32 __kf_p1) {
    (trace_kgsl_gen8_irq_status)(__kf_p0, __kf_p1);
}

void __kabi_asm_msm_kgsl_adreno_gen8_132(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_gen8.c\"; .popsection; .long 14472b - .; .short 1417; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU adreno_gen8 | 10 static-inline wrappers | 1 asm helpers | tracepoints=false */
