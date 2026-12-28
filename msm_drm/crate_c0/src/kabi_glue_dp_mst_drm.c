/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::dp_mst_drm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/errno.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_atomic_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_atomic_state_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_atomic.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_fixed.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/display/drm_dp_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/display/drm_dp_mst_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_kms.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_connector.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_drm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_debug.h"

bool __kabi_wrap_msm_drm_c0_drm_atomic_crtc_needs_modeset(const struct drm_crtc_state * __kf_p0) {
    return (drm_atomic_crtc_needs_modeset)(__kf_p0);
}

struct drm_crtc_state * __kabi_wrap_msm_drm_c0_drm_atomic_get_new_crtc_state(const struct drm_atomic_commit * __kf_p0, struct drm_crtc * __kf_p1) {
    return (drm_atomic_get_new_crtc_state)(__kf_p0, __kf_p1);
}

struct drm_bridge * __kabi_wrap_msm_drm_c0_drm_bridge_chain_get_first_bridge(struct drm_encoder * __kf_p0) {
    return (drm_bridge_chain_get_first_bridge)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_drm_modeset_is_locked(struct drm_modeset_lock * __kf_p0) {
    return (drm_modeset_is_locked)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_kref_init(struct kref * __kf_p0) {
    (kref_init)(__kf_p0);
}

struct drm_dp_mst_topology_state * __kabi_wrap_msm_drm_c0_to_drm_dp_mst_topology_state(struct drm_private_state * __kf_p0) {
    return (to_drm_dp_mst_topology_state)(__kf_p0);
}

void __kabi_asm_msm_drm_c0_dp_mst_drm_1(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"dp/dp_mst_drm.c\"; .popsection; .long 14472b - .; .short 243; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c0_dp_mst_drm_2(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"dp/dp_mst_drm.c\"; .popsection; .long 14472b - .; .short 1547; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c0_dp_mst_drm_3(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"dp/dp_mst_drm.c\"; .popsection; .long 14472b - .; .short 1554; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c0_dp_mst_drm_4(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"dp/dp_mst_drm.c\"; .popsection; .long 14472b - .; .short 1566; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c0_dp_mst_drm_5(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"dp/dp_mst_drm.c\"; .popsection; .long 14472b - .; .short 1602; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c0_dp_mst_drm_6(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"dp/dp_mst_drm.c\"; .popsection; .long 14472b - .; .short 1609; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c0_dp_mst_drm_7(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"dp/dp_mst_drm.c\"; .popsection; .long 14472b - .; .short 1621; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c0_dp_mst_drm_8(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"dp/dp_mst_drm.c\"; .popsection; .long 14472b - .; .short 1635; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU dp_mst_drm | 6 static-inline wrappers | 8 asm helpers | tracepoints=false */
