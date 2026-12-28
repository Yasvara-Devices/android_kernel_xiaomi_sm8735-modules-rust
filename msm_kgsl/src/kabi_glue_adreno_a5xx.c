/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_a5xx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk/qcom.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware/qcom/qcom_scm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_a5xx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_a5xx_packets.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_pm4types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"

void __kabi_wrap_msm_kgsl_a5xx_coresight_init(struct adreno_device * __kf_p0) {
    (a5xx_coresight_init)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_a5xx_has_gpmu(struct adreno_device * __kf_p0) {
    return (a5xx_has_gpmu)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_compare_pfp_version(struct adreno_device * __kf_p0, unsigned int __kf_p1) {
    return (adreno_compare_pfp_version)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_kgsl_adreno_is_a505_or_a506(struct adreno_device * __kf_p0) {
    return (adreno_is_a505_or_a506)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a508(struct adreno_device * __kf_p0) {
    return (adreno_is_a508)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a510(struct adreno_device * __kf_p0) {
    return (adreno_is_a510)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a512(struct adreno_device * __kf_p0) {
    return (adreno_is_a512)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a530(struct adreno_device * __kf_p0) {
    return (adreno_is_a530)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a530v2(struct adreno_device * __kf_p0) {
    return (adreno_is_a530v2)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a540(struct adreno_device * __kf_p0) {
    return (adreno_is_a540)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_adreno_is_preemption_enabled(struct adreno_device * __kf_p0) {
    return (adreno_is_preemption_enabled)(__kf_p0);
}

bool __kabi_wrap_msm_kgsl_adreno_preemption_feature_set(struct adreno_device * __kf_p0) {
    return (adreno_preemption_feature_set)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_adreno_reg_offset_init(u32 * __kf_p0) {
    (adreno_reg_offset_init)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_wait_for_halt_ack(struct kgsl_device * __kf_p0, int __kf_p1, unsigned int __kf_p2) {
    return (adreno_wait_for_halt_ack)(__kf_p0, __kf_p1, __kf_p2);
}

u32 __kabi_wrap_msm_kgsl_counter_delta(struct kgsl_device * __kf_p0, unsigned int __kf_p1, unsigned int * __kf_p2) {
    return (counter_delta)(__kf_p0, __kf_p1, __kf_p2);
}

uint __kabi_wrap_msm_kgsl_cp_gpuaddr(struct adreno_device * __kf_p0, uint * __kf_p1, uint64_t __kf_p2) {
    return (cp_gpuaddr)(__kf_p0, __kf_p1, __kf_p2);
}

uint __kabi_wrap_msm_kgsl_cp_mem_packet(struct adreno_device * __kf_p0, int __kf_p1, uint __kf_p2, uint __kf_p3) {
    return (cp_mem_packet)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

uint __kabi_wrap_msm_kgsl_cp_packet(struct adreno_device * __kf_p0, int __kf_p1, uint __kf_p2) {
    return (cp_packet)(__kf_p0, __kf_p1, __kf_p2);
}

u32 __kabi_wrap_msm_kgsl_cp_protected_mode(struct adreno_device * __kf_p0, u32 * __kf_p1, int __kf_p2) {
    return (cp_protected_mode)(__kf_p0, __kf_p1, __kf_p2);
}

uint __kabi_wrap_msm_kgsl_cp_type4_packet(uint __kf_p0, uint __kf_p1) {
    return (cp_type4_packet)(__kf_p0, __kf_p1);
}

uint __kabi_wrap_msm_kgsl_cp_type7_packet(uint __kf_p0, uint __kf_p1) {
    return (cp_type7_packet)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_kgsl_regrmw(struct kgsl_device * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3) {
    (kgsl_regrmw)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_kgsl_regwrite(struct kgsl_device * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2) {
    (kgsl_regwrite)(__kf_p0, __kf_p1, __kf_p2);
}

const struct adreno_a5xx_core * __kabi_wrap_msm_kgsl_to_a5xx_core(struct adreno_device * __kf_p0) {
    return (to_a5xx_core)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_udelay(unsigned long __kf_p0) {
    (udelay)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t21_trace_adreno_sp_tp(unsigned long __kf_p0) {
    (trace_adreno_sp_tp)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t21_trace_kgsl_a5xx_irq_status(struct adreno_device * __kf_p0, unsigned int __kf_p1) {
    (trace_kgsl_a5xx_irq_status)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t21_trace_kgsl_clock_throttling(int __kf_p0, int __kf_p1, int __kf_p2, int __kf_p3, int64_t __kf_p4) {
    (trace_kgsl_clock_throttling)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_asm_msm_kgsl_adreno_a5xx_85(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a5xx.c\"; .popsection; .long 14472b - .; .short 1260; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU adreno_a5xx | 28 static-inline wrappers | 1 asm helpers | tracepoints=false */
