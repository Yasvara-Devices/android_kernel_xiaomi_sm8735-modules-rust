/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_encoder */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kthread.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/input.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/include/linux/sde_rsc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mm-drivers/hw_fence/include/msm_hw_fence.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_kms.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_probe_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_edid.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_hw_intf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_encoder.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_encoder_phys.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_hw_dsc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_hw_vdc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_crtc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_core_irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_hw_qdss.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_encoder_dce.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_sde_encoder.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dsi/dsi_drm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_panel_id.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_dsi_display.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_lhbm.h"

void __kabi_wrap_msm_drm_c0_arch_local_irq_restore(unsigned long __kf_p0) {
    (arch_local_irq_restore)(__kf_p0);
}

unsigned long __kabi_wrap_msm_drm_c0_arch_local_irq_save(void) {
    return (arch_local_irq_save)();
}

void __kabi_wrap_msm_drm_c0_atomic64_inc(atomic64_t * __kf_p0) {
    (atomic64_inc)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_atomic64_set(atomic64_t * __kf_p0, s64 __kf_p1) {
    (atomic64_set)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c0_atomic_add_unless(atomic_t * __kf_p0, int __kf_p1, int __kf_p2) {
    return (atomic_add_unless)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_drm_c0_cpumask_clear(struct cpumask * __kf_p0) {
    (cpumask_clear)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_cpumask_set_cpu(unsigned int __kf_p0, struct cpumask * __kf_p1) {
    (cpumask_set_cpu)(__kf_p0, __kf_p1);
}

struct drm_crtc * __kabi_wrap_msm_drm_c0_drm_crtc_find(struct drm_device * __kf_p0, struct drm_file * __kf_p1, uint32_t __kf_p2) {
    return (drm_crtc_find)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_msm_drm_c0_drm_encoder_helper_add(struct drm_encoder * __kf_p0, const struct drm_encoder_helper_funcs * __kf_p1) {
    (drm_encoder_helper_add)(__kf_p0, __kf_p1);
}

ktime_t __kabi_wrap_msm_drm_c0_hrtimer_get_expires(const struct hrtimer * __kf_p0) {
    return (hrtimer_get_expires)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_hrtimer_start(struct hrtimer * __kf_p0, ktime_t __kf_p1, const enum hrtimer_mode __kf_p2) {
    (hrtimer_start)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_msm_drm_c0_hweight_long(unsigned long __kf_p0) {
    return (hweight_long)(__kf_p0);
}

ktime_t __kabi_wrap_msm_drm_c0_ktime_add_ms(const ktime_t __kf_p0, const u64 __kf_p1) {
    return (ktime_add_ms)(__kf_p0, __kf_p1);
}

u64 __kabi_wrap_msm_drm_c0_ktime_get_ns(void) {
    return (ktime_get_ns)();
}

bool __kabi_wrap_msm_drm_c0_msm_atomic_needs_modeset(struct drm_crtc_state * __kf_p0, struct drm_connector_state * __kf_p1) {
    return (msm_atomic_needs_modeset)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c0_msm_is_mode_seamless_poms_to_cmd(const struct msm_display_mode * __kf_p0) {
    return (msm_is_mode_seamless_poms_to_cmd)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_msm_is_mode_seamless_poms_to_vid(const struct msm_display_mode * __kf_p0) {
    return (msm_is_mode_seamless_poms_to_vid)(__kf_p0);
}

ktime_t __kabi_wrap_msm_drm_c0_ns_to_ktime(u64 __kf_p0) {
    return (ns_to_ktime)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_pm_runtime_status_suspended(struct device * __kf_p0) {
    return (pm_runtime_status_suspended)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_sde_connector_backlight_lock(struct sde_connector * __kf_p0, bool __kf_p1) {
    (sde_connector_backlight_lock)(__kf_p0, __kf_p1);
}

uint64_t __kabi_wrap_msm_drm_c0_sde_connector_get_lp(struct drm_connector * __kf_p0) {
    return (sde_connector_get_lp)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_sde_connector_set_old_topology_name(struct drm_connector_state * __kf_p0, enum sde_rm_topology_name __kf_p1) {
    return (sde_connector_set_old_topology_name)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_drm_c0_sde_connector_state_get_compression_info(struct drm_connector_state * __kf_p0, struct msm_compression_info * __kf_p1) {
    return (sde_connector_state_get_compression_info)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_drm_c0_sde_connector_state_get_topology(struct drm_connector_state * __kf_p0, struct msm_display_topology * __kf_p1) {
    return (sde_connector_state_get_topology)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c0_sde_crtc_atomic_check_has_modeset(struct drm_atomic_commit * __kf_p0, struct drm_crtc * __kf_p1) {
    return (sde_crtc_atomic_check_has_modeset)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_drm_c0_sde_crtc_frame_pending(struct drm_crtc * __kf_p0) {
    return (sde_crtc_frame_pending)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_crtc_no_frame_in_progress(struct drm_crtc * __kf_p0) {
    return (sde_crtc_no_frame_in_progress)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_encoder_check_ctl_done_support(struct drm_encoder * __kf_p0) {
    return (sde_encoder_check_ctl_done_support)(__kf_p0);
}

enum sde_3d_blend_mode __kabi_wrap_msm_drm_c0_sde_encoder_helper_get_3d_blend_mode(struct sde_encoder_phys * __kf_p0) {
    return (sde_encoder_helper_get_3d_blend_mode)(__kf_p0);
}

u32 __kabi_wrap_msm_drm_c0_sde_encoder_helper_get_ctl_flush(struct sde_encoder_phys * __kf_p0) {
    return (sde_encoder_helper_get_ctl_flush)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_encoder_in_video_psr(struct drm_encoder * __kf_p0) {
    return (sde_encoder_in_video_psr)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_encoder_master_in_solo_mode(struct sde_encoder_phys * __kf_p0) {
    return (sde_encoder_master_in_solo_mode)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_encoder_phys_has_role_master_dpu_master_intf(struct sde_encoder_phys * __kf_p0) {
    return (sde_encoder_phys_has_role_master_dpu_master_intf)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_encoder_phys_has_role_slave_dpu_master_intf(struct sde_encoder_phys * __kf_p0) {
    return (sde_encoder_phys_has_role_slave_dpu_master_intf)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_sde_encoder_phys_inc_pending(struct sde_encoder_phys * __kf_p0) {
    return (sde_encoder_phys_inc_pending)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_encoder_phys_is_cwb_disabling(struct sde_encoder_phys * __kf_p0, struct drm_crtc * __kf_p1) {
    return (sde_encoder_phys_is_cwb_disabling)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_drm_c0_sde_rm_topology_get_num_lm(struct sde_rm * __kf_p0, enum sde_rm_topology_name __kf_p1) {
    return (sde_rm_topology_get_num_lm)(__kf_p0, __kf_p1);
}

struct sde_rsc_client * __kabi_wrap_msm_drm_c0_sde_rsc_client_create(u32 __kf_p0, char * __kf_p1, enum sde_rsc_client_type __kf_p2, u32 __kf_p3) {
    return (sde_rsc_client_create)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_drm_c0_sde_rsc_client_destroy(struct sde_rsc_client * __kf_p0) {
    (sde_rsc_client_destroy)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_sde_rsc_client_get_vsync_refcount(struct sde_rsc_client * __kf_p0) {
    return (sde_rsc_client_get_vsync_refcount)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_rsc_client_is_state_update_complete(struct sde_rsc_client * __kf_p0) {
    return (sde_rsc_client_is_state_update_complete)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_sde_rsc_client_reset_vsync_refcount(struct sde_rsc_client * __kf_p0) {
    return (sde_rsc_client_reset_vsync_refcount)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_sde_rsc_client_state_update(struct sde_rsc_client * __kf_p0, enum sde_rsc_state __kf_p1, struct sde_rsc_cmd_config * __kf_p2, int __kf_p3, int * __kf_p4) {
    return (sde_rsc_client_state_update)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

struct sde_hw_dsc * __kabi_wrap_msm_drm_c0_to_sde_hw_dsc(struct sde_hw_blk_reg_map * __kf_p0) {
    return (to_sde_hw_dsc)(__kf_p0);
}

struct sde_hw_intf * __kabi_wrap_msm_drm_c0_to_sde_hw_intf(struct sde_hw_blk_reg_map * __kf_p0) {
    return (to_sde_hw_intf)(__kf_p0);
}

struct sde_hw_pingpong * __kabi_wrap_msm_drm_c0_to_sde_hw_pingpong(struct sde_hw_blk_reg_map * __kf_p0) {
    return (to_sde_hw_pingpong)(__kf_p0);
}

struct sde_hw_qdss * __kabi_wrap_msm_drm_c0_to_sde_hw_qdss(struct sde_hw_blk_reg_map * __kf_p0) {
    return (to_sde_hw_qdss)(__kf_p0);
}

struct sde_hw_vdc * __kabi_wrap_msm_drm_c0_to_sde_hw_vdc(struct sde_hw_blk_reg_map * __kf_p0) {
    return (to_sde_hw_vdc)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_t37_trace_sde_encoder_underrun(u32 __kf_p0, u32 __kf_p1) {
    (trace_sde_encoder_underrun)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_t37_trace_sde_hw_fence_status(u32 __kf_p0, char * __kf_p1, u32 __kf_p2, u32 __kf_p3) {
    (trace_sde_hw_fence_status)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_msm_drm_c0_t37_trace_sde_perf_uidle_cntr(u32 __kf_p0, u32 __kf_p1, u32 __kf_p2, u32 __kf_p3, u32 __kf_p4, u32 __kf_p5, u32 __kf_p6, u32 __kf_p7) {
    (trace_sde_perf_uidle_cntr)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

void __kabi_wrap_msm_drm_c0_t37_trace_sde_perf_uidle_status(u32 __kf_p0, u32 __kf_p1, u32 __kf_p2, u32 __kf_p3, u32 __kf_p4, u32 __kf_p5, u32 __kf_p6, u32 __kf_p7, u32 __kf_p8, u32 __kf_p9, u32 __kf_p10) {
    (trace_sde_perf_uidle_status)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7, __kf_p8, __kf_p9, __kf_p10);
}

void __kabi_wrap_msm_drm_c0_t37_trace_sde_perf_uidle_status_v1(u32 __kf_p0, u32 __kf_p1, u32 __kf_p2, u32 __kf_p3, u32 __kf_p4, u32 __kf_p5, u32 __kf_p6, u32 __kf_p7, u32 __kf_p8) {
    (trace_sde_perf_uidle_status_v1)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7, __kf_p8);
}

void __kabi_wrap_msm_drm_c0_t37_trace_tracing_mark_write(char __kf_p0, const struct task_struct * __kf_p1, const char * __kf_p2, int __kf_p3) {
    (trace_tracing_mark_write)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_asm_msm_drm_c0_sde_encoder_11(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"sde/sde_encoder.c\"; .popsection; .long 14472b - .; .short 8398; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU sde_encoder | 54 static-inline wrappers | 1 asm helpers | tracepoints=false */
