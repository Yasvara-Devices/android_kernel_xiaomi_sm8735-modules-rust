/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_encoder_phys_vid */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_encoder_phys.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_core_irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_fixed.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_sde_encoder.h"

void __kabi_wrap_msm_drm_c0_drm_atomic_commit_put(struct drm_atomic_commit * __kf_p0) {
    (drm_atomic_commit_put)(__kf_p0);
}

u64 __kabi_wrap_msm_drm_c0_hrtimer_forward_now(struct hrtimer * __kf_p0, ktime_t __kf_p1) {
    return (hrtimer_forward_now)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c0_ktime_after(const ktime_t __kf_p0, const ktime_t __kf_p1) {
    return (ktime_after)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_msm_drm_c0_sde_encoder_get_pclk_factor(struct drm_encoder * __kf_p0) {
    return (sde_encoder_get_pclk_factor)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_encoder_helper_flush_in_sync_mode(struct sde_encoder_phys * __kf_p0) {
    return (sde_encoder_helper_flush_in_sync_mode)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_encoder_phys_needs_single_flush(struct sde_encoder_phys * __kf_p0) {
    return (sde_encoder_phys_needs_single_flush)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_t39_trace_tracing_mark_write(char __kf_p0, const struct task_struct * __kf_p1, const char * __kf_p2, int __kf_p3) {
    (trace_tracing_mark_write)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_12(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"sde/sde_encoder_phys_vid.c\"; .popsection; .long 14472b - .; .short 301; .short (1 << 0)|((1 << 1) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_13(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"sde/sde_encoder_phys_vid.c\"; .popsection; .long 14472b - .; .short 969; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_14(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"sde/sde_encoder_phys_vid.c\"; .popsection; .long 14472b - .; .short 1882; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_15(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"sde/sde_encoder_phys_vid.c\"; .popsection; .long 14472b - .; .short 2482; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_16(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"sde/sde_encoder_phys_vid.c\"; .popsection; .long 14472b - .; .short 2535; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c0_sde_encoder_phys_vid_17(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"sde/sde_encoder_phys_vid.c\"; .popsection; .long 14472b - .; .short 2597; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU sde_encoder_phys_vid | 7 static-inline wrappers | 6 asm helpers | tracepoints=false */
