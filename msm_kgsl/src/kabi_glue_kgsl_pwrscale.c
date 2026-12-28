/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::kgsl_pwrscale */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/devfreq_cooling.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_bus.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"

int __kabi_wrap_msm_kgsl_dev_pm_opp_add(struct device * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2) {
    return (dev_pm_opp_add)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_kgsl_dev_set_drvdata(struct device * __kf_p0, void * __kf_p1) {
    (dev_set_drvdata)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_devfreq_gpubw_exit(void) {
    (devfreq_gpubw_exit)();
}

int __kabi_wrap_msm_kgsl_devfreq_gpubw_init(void) {
    return (devfreq_gpubw_init)();
}

s64 __kabi_wrap_msm_kgsl_ktime_us_delta(const ktime_t __kf_p0, const ktime_t __kf_p1) {
    return (ktime_us_delta)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_msm_adreno_tz_exit(void) {
    (msm_adreno_tz_exit)();
}

int __kabi_wrap_msm_kgsl_msm_adreno_tz_init(void) {
    return (msm_adreno_tz_init)();
}

void __kabi_wrap_msm_kgsl_t9_trace_kgsl_pwrstats(struct kgsl_device * __kf_p0, s64 __kf_p1, struct kgsl_power_stats * __kf_p2, u32 __kf_p3) {
    (trace_kgsl_pwrstats)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_asm_msm_kgsl_kgsl_pwrscale_20(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_pwrscale.c\"; .popsection; .long 14472b - .; .short 102; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_pwrscale_21(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_pwrscale.c\"; .popsection; .long 14472b - .; .short 138; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_pwrscale_22(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_pwrscale.c\"; .popsection; .long 14472b - .; .short 168; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_pwrscale_23(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_pwrscale.c\"; .popsection; .long 14472b - .; .short 188; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_pwrscale_24(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_pwrscale.c\"; .popsection; .long 14472b - .; .short 741; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU kgsl_pwrscale | 8 static-inline wrappers | 5 asm helpers | tracepoints=false */
