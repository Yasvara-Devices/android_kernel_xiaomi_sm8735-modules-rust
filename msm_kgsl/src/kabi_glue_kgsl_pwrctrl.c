/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::kgsl_pwrctrl */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk/qcom.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interconnect.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_domain.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_runtime.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/thermal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/include/linux/msm_kgsl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/units.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/dcvs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_bus.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_power_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_sysfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_util.h"

void __kabi_wrap_msm_kgsl_atomic64_set(atomic64_t * __kf_p0, s64 __kf_p1) {
    (atomic64_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_clk_disable_unprepare(struct clk * __kf_p0) {
    (clk_disable_unprepare)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_clk_prepare_enable(struct clk * __kf_p0) {
    return (clk_prepare_enable)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_dev_pm_qos_request_active(struct dev_pm_qos_request * __kf_p0) {
    return (dev_pm_qos_request_active)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_dev_pm_syscore_device(struct device * __kf_p0, bool __kf_p1) {
    (dev_pm_syscore_device)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_kgsl_mmu_disable_clk(struct kgsl_mmu * __kf_p0) {
    (kgsl_mmu_disable_clk)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_mmu_enable_clk(struct kgsl_mmu * __kf_p0) {
    (kgsl_mmu_enable_clk)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_mmu_send_tlb_hint(struct kgsl_mmu * __kf_p0, bool __kf_p1) {
    (kgsl_mmu_send_tlb_hint)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_msm_kgsl_kgsl_pwrctrl_active_freq(struct kgsl_pwrctrl * __kf_p0) {
    return (kgsl_pwrctrl_active_freq)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_kgsl_start_idle_timer(struct kgsl_device * __kf_p0) {
    (kgsl_start_idle_timer)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_pm_runtime_disable(struct device * __kf_p0) {
    (pm_runtime_disable)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_pm_runtime_put_sync(struct device * __kf_p0) {
    return (pm_runtime_put_sync)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_pm_runtime_resume_and_get(struct device * __kf_p0) {
    return (pm_runtime_resume_and_get)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_preempt_count(void) {
    return (preempt_count)();
}

void __kabi_wrap_msm_kgsl_reinit_completion(struct completion * __kf_p0) {
    (reinit_completion)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t8_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t8_trace_gpu_frequency(u32 __kf_p0, u32 __kf_p1) {
    (trace_gpu_frequency)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t8_trace_kgsl_bus(struct kgsl_device * __kf_p0, bool __kf_p1) {
    (trace_kgsl_bus)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t8_trace_kgsl_clk(struct kgsl_device * __kf_p0, bool __kf_p1, unsigned int __kf_p2) {
    (trace_kgsl_clk)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_t8_trace_kgsl_constraint(struct kgsl_device * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3) {
    (trace_kgsl_constraint)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t8_trace_kgsl_gpu_frequency(unsigned int __kf_p0, unsigned int __kf_p1) {
    (trace_kgsl_gpu_frequency)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t8_trace_kgsl_gpubusy(struct kgsl_device * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2) {
    (trace_kgsl_gpubusy)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_t8_trace_kgsl_irq(struct kgsl_device * __kf_p0, bool __kf_p1) {
    (trace_kgsl_irq)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t8_trace_kgsl_pwr_request_state(struct kgsl_device * __kf_p0, unsigned int __kf_p1) {
    (trace_kgsl_pwr_request_state)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t8_trace_kgsl_pwr_set_state(struct kgsl_device * __kf_p0, unsigned int __kf_p1) {
    (trace_kgsl_pwr_set_state)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t8_trace_kgsl_rail(struct kgsl_device * __kf_p0, bool __kf_p1) {
    (trace_kgsl_rail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t8_trace_kgsl_thermal_constraint(s32 __kf_p0) {
    (trace_kgsl_thermal_constraint)(__kf_p0);
}

void __kabi_asm_msm_kgsl_kgsl_pwrctrl_16(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_pwrctrl.c\"; .popsection; .long 14472b - .; .short 1760; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_pwrctrl_17(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_pwrctrl.c\"; .popsection; .long 14472b - .; .short 2139; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_pwrctrl_18(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_pwrctrl.c\"; .popsection; .long 14472b - .; .short 2146; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_pwrctrl_19(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_pwrctrl.c\"; .popsection; .long 14472b - .; .short 2508; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU kgsl_pwrctrl | 27 static-inline wrappers | 4 asm helpers | tracepoints=false */
