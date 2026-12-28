/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_kgsl::kgsl_vbo */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interval_tree.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/seq_file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sync_file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_reclaim.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_sharedmem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/graphics-kernel/kgsl_trace.h"

bool __kabi_wrap_msm_kgsl_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t16_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_wrap_msm_kgsl_t16_trace_kgsl_mem_add_bind_range(struct kgsl_mem_entry * __kf_p0, u64 __kf_p1, struct kgsl_mem_entry * __kf_p2, u64 __kf_p3) {
    (trace_kgsl_mem_add_bind_range)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_kgsl_t16_trace_kgsl_mem_remove_bind_range(struct kgsl_mem_entry * __kf_p0, u64 __kf_p1, struct kgsl_mem_entry * __kf_p2, u64 __kf_p3) {
    (trace_kgsl_mem_remove_bind_range)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_asm_msm_kgsl_kgsl_vbo_64(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_vbo.c\"; .popsection; .long 14472b - .; .short 221; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_kgsl_kgsl_vbo_65(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"kgsl_vbo.c\"; .popsection; .long 14472b - .; .short 338; .short (1 << 0)|((1 << 1) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU kgsl_vbo | 4 static-inline wrappers | 2 asm helpers | tracepoints=false */
