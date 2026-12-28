/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_a6xx_gmu */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/dt-bindings/power/qcom-rpmpd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/component.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-map-ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interconnect.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/regulator/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/mailbox/qmp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/cmd-db.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_a6xx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_bus.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"

int __kabi_wrap_msm_kgsl__CMD_MSG_HDR(u32 * __kf_p0, int __kf_p1, size_t __kf_p2) {
    return (_CMD_MSG_HDR)(__kf_p0, __kf_p1, __kf_p2);
}

u32 __kabi_wrap_msm_kgsl___raw_readl(const volatile void * __kf_p0) {
    return (__raw_readl)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a618(struct adreno_device * __kf_p0) {
    return (adreno_is_a618)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a619(struct adreno_device * __kf_p0) {
    return (adreno_is_a619)(__kf_p0);
}

int __kabi_wrap_msm_kgsl_adreno_is_a640v2(struct adreno_device * __kf_p0) {
    return (adreno_is_a640v2)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_arch_local_irq_restore(unsigned long __kf_p0) {
    (arch_local_irq_restore)(__kf_p0);
}

unsigned long __kabi_wrap_msm_kgsl_arch_local_irq_save(void) {
    return (arch_local_irq_save)();
}

void __kabi_wrap_msm_kgsl_clk_bulk_disable_unprepare(int __kf_p0, const struct clk_bulk_data * __kf_p1) {
    (clk_bulk_disable_unprepare)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_kgsl_clk_bulk_prepare_enable(int __kf_p0, const struct clk_bulk_data * __kf_p1) {
    return (clk_bulk_prepare_enable)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_msm_kgsl_hfi_get_gmu_sz_alignment(u32 __kf_p0) {
    return (hfi_get_gmu_sz_alignment)(__kf_p0);
}

u32 __kabi_wrap_msm_kgsl_hfi_get_gmu_va_alignment(u32 __kf_p0) {
    return (hfi_get_gmu_va_alignment)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_ndelay(unsigned long __kf_p0) {
    (ndelay)(__kf_p0);
}

const struct a6xx_gpudev * __kabi_wrap_msm_kgsl_to_a6xx_gpudev(const struct adreno_gpudev * __kf_p0) {
    return (to_a6xx_gpudev)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t27_trace_gmu_ao_sync(u64 __kf_p0) {
    (trace_gmu_ao_sync)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t27_trace_kgsl_active_count(struct kgsl_device * __kf_p0, unsigned long __kf_p1) {
    (trace_kgsl_active_count)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t27_trace_kgsl_buslevel(struct kgsl_device * __kf_p0, u32 __kf_p1, u32 __kf_p2, u32 __kf_p3) {
    (trace_kgsl_buslevel)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t27_trace_kgsl_gmu_oob_clear(unsigned int __kf_p0) {
    (trace_kgsl_gmu_oob_clear)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t27_trace_kgsl_gmu_oob_set(unsigned int __kf_p0) {
    (trace_kgsl_gmu_oob_set)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t27_trace_kgsl_gmu_pwrlevel(unsigned long __kf_p0, unsigned long __kf_p1) {
    (trace_kgsl_gmu_pwrlevel)(__kf_p0, __kf_p1);
}

void __kabi_asm_msm_kgsl_adreno_a6xx_gmu_87(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a6xx_gmu.c\"; .popsection; .long 14472b - .; .short 602; .short (1 << 0)|((1 << 1) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_a6xx_gmu_88(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a6xx_gmu.c\"; .popsection; .long 14472b - .; .short 951; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_a6xx_gmu_89(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a6xx_gmu.c\"; .popsection; .long 14472b - .; .short 1372; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_a6xx_gmu_90(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a6xx_gmu.c\"; .popsection; .long 14472b - .; .short 2191; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_a6xx_gmu_91(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a6xx_gmu.c\"; .popsection; .long 14472b - .; .short 3204; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_a6xx_gmu_92(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a6xx_gmu.c\"; .popsection; .long 14472b - .; .short 3342; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_a6xx_gmu_93(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a6xx_gmu.c\"; .popsection; .long 14472b - .; .short 3496; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_a6xx_gmu_94(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_a6xx_gmu.c\"; .popsection; .long 14472b - .; .short 3562; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU adreno_a6xx_gmu | 19 static-inline wrappers | 8 asm helpers | tracepoints=false */
