/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c1::msm_atomic */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_panel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_vblank.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_gem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_kms.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_atomic_uapi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-fence-chain.h"

void __kabi_wrap_msm_drm_c1___remove_wait_queue(struct wait_queue_head * __kf_p0, struct wait_queue_entry * __kf_p1) {
    (__remove_wait_queue)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_msm_drm_c1__kmalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kmalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_msm_drm_c1_arch_static_branch(struct static_key *const __kf_p0, const bool __kf_p1) {
    return (arch_static_branch)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c1_arch_static_branch_jump(struct static_key *const __kf_p0, const bool __kf_p1) {
    return (arch_static_branch_jump)(__kf_p0, __kf_p1);
}

struct dma_fence * __kabi_wrap_msm_drm_c1_dma_fence_get(struct dma_fence * __kf_p0) {
    return (dma_fence_get)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_dma_fence_put(struct dma_fence * __kf_p0) {
    (dma_fence_put)(__kf_p0);
}

struct drm_atomic_commit * __kabi_wrap_msm_drm_c1_drm_atomic_commit_get(struct drm_atomic_commit * __kf_p0) {
    return (drm_atomic_commit_get)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_drm_atomic_commit_put(struct drm_atomic_commit * __kf_p0) {
    (drm_atomic_commit_put)(__kf_p0);
}

struct drm_crtc_state * __kabi_wrap_msm_drm_c1_drm_atomic_get_old_crtc_state(const struct drm_atomic_commit * __kf_p0, struct drm_crtc * __kf_p1) {
    return (drm_atomic_get_old_crtc_state)(__kf_p0, __kf_p1);
}

struct drm_bridge * __kabi_wrap_msm_drm_c1_drm_bridge_chain_get_first_bridge(struct drm_encoder * __kf_p0) {
    return (drm_bridge_chain_get_first_bridge)(__kf_p0);
}

u32 __kabi_wrap_msm_drm_c1_drm_connector_mask(const struct drm_connector * __kf_p0) {
    return (drm_connector_mask)(__kf_p0);
}

uint32_t __kabi_wrap_msm_drm_c1_drm_crtc_mask(const struct drm_crtc * __kf_p0) {
    return (drm_crtc_mask)(__kf_p0);
}

unsigned int __kabi_wrap_msm_drm_c1_drm_plane_index(const struct drm_plane * __kf_p0) {
    return (drm_plane_index)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c1_msm_atomic_needs_modeset(struct drm_crtc_state * __kf_p0, struct drm_connector_state * __kf_p1) {
    return (msm_atomic_needs_modeset)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c1_msm_is_mode_seamless(const struct msm_display_mode * __kf_p0) {
    return (msm_is_mode_seamless)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c1_msm_is_mode_seamless_dms(const struct msm_display_mode * __kf_p0) {
    return (msm_is_mode_seamless_dms)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c1_msm_is_mode_seamless_dyn_clk(const struct msm_display_mode * __kf_p0) {
    return (msm_is_mode_seamless_dyn_clk)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c1_msm_is_mode_seamless_poms(const struct msm_display_mode * __kf_p0) {
    return (msm_is_mode_seamless_poms)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c1_msm_is_mode_seamless_vrr(const struct msm_display_mode * __kf_p0) {
    return (msm_is_mode_seamless_vrr)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c1_msm_is_private_mode_changed(struct drm_connector_state * __kf_p0) {
    return (msm_is_private_mode_changed)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c1_msm_needs_vblank_pre_modeset(const struct msm_display_mode * __kf_p0) {
    return (msm_needs_vblank_pre_modeset)(__kf_p0);
}

size_t __kabi_wrap_msm_drm_c1_size_mul(size_t __kf_p0, size_t __kf_p1) {
    return (size_mul)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c1_spin_lock(spinlock_t * __kf_p0) {
    (spin_lock)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_spin_unlock(spinlock_t * __kf_p0) {
    (spin_unlock)(__kf_p0);
}

void __kabi_wrap_msm_drm_c1_t16_trace_tracing_mark_write(char __kf_p0, const struct task_struct * __kf_p1, const char * __kf_p2, int __kf_p3) {
    (trace_tracing_mark_write)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_asm_msm_drm_c1_msm_atomic_2(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_atomic.c\"; .popsection; .long 14472b - .; .short 224; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c1_msm_atomic_3(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_atomic.c\"; .popsection; .long 14472b - .; .short 902; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU msm_atomic | 25 static-inline wrappers | 2 asm helpers | tracepoints=false */
