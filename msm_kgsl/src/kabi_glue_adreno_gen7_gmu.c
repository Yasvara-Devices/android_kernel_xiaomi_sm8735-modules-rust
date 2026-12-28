/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::adreno_gen7_gmu */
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
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_gen7.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/adreno_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_bus.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"

struct rb_node * __kabi_wrap_msm_kgsl_rb_first(const struct rb_root * __kf_p0) {
    return (rb_first)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_rb_link_node(struct rb_node * __kf_p0, struct rb_node * __kf_p1, struct rb_node ** __kf_p2) {
    (rb_link_node)(__kf_p0, __kf_p1, __kf_p2);
}

const struct gen7_gpudev * __kabi_wrap_msm_kgsl_to_gen7_gpudev(const struct adreno_gpudev * __kf_p0) {
    return (to_gen7_gpudev)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t42_trace_gmu_ao_sync(u64 __kf_p0) {
    (trace_gmu_ao_sync)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t42_trace_kgsl_active_count(struct kgsl_device * __kf_p0, unsigned long __kf_p1) {
    (trace_kgsl_active_count)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_kgsl_t42_trace_kgsl_buslevel(struct kgsl_device * __kf_p0, u32 __kf_p1, u32 __kf_p2, u32 __kf_p3) {
    (trace_kgsl_buslevel)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t42_trace_kgsl_gmu_oob_clear(unsigned int __kf_p0) {
    (trace_kgsl_gmu_oob_clear)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t42_trace_kgsl_gmu_oob_set(unsigned int __kf_p0) {
    (trace_kgsl_gmu_oob_set)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t42_trace_kgsl_gmu_pwrlevel(unsigned long __kf_p0, unsigned long __kf_p1) {
    (trace_kgsl_gmu_pwrlevel)(__kf_p0, __kf_p1);
}

void __kabi_asm_msm_kgsl_adreno_gen7_gmu_112(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_gen7_gmu.c\"; .popsection; .long 14472b - .; .short 642; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_gen7_gmu_113(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_gen7_gmu.c\"; .popsection; .long 14472b - .; .short 879; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_gen7_gmu_114(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_gen7_gmu.c\"; .popsection; .long 14472b - .; .short 1783; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_gen7_gmu_115(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_gen7_gmu.c\"; .popsection; .long 14472b - .; .short 2075; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_gen7_gmu_116(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_gen7_gmu.c\"; .popsection; .long 14472b - .; .short 2838; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_gen7_gmu_117(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_gen7_gmu.c\"; .popsection; .long 14472b - .; .short 2981; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_gen7_gmu_118(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_gen7_gmu.c\"; .popsection; .long 14472b - .; .short 3130; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_adreno_gen7_gmu_119(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"adreno_gen7_gmu.c\"; .popsection; .long 14472b - .; .short 3196; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU adreno_gen7_gmu | 9 static-inline wrappers | 8 asm helpers | tracepoints=false */
