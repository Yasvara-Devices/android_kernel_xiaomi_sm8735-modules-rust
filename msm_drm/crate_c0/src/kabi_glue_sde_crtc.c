/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_crtc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sort.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/include/uapi/display/drm/sde_drm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_crtc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_probe_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_flip_work.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/of_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mm-drivers/sync_fence/include/qcom_sync_file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/include/uapi/display/drm/msm_drm_aiqe.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_kms.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_hw_dspp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_crtc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_plane.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_vbif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_color_processing_aiqe.h"

const struct drm_plane_state * __kabi_wrap_msm_drm_c0___drm_atomic_get_current_plane_state(const struct drm_atomic_commit * __kf_p0, struct drm_plane * __kf_p1) {
    return (__drm_atomic_get_current_plane_state)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_drm_c0_atomic_dec_return(atomic_t * __kf_p0) {
    return (atomic_dec_return)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_atomic_inc_return(atomic_t * __kf_p0) {
    return (atomic_inc_return)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_bitmap_empty(const unsigned long * __kf_p0, unsigned int __kf_p1) {
    return (bitmap_empty)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_clear_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (clear_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c0_const_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (const_test_bit)(__kf_p0, __kf_p1);
}

u64 __kabi_wrap_msm_drm_c0_div_u64(u64 __kf_p0, u32 __kf_p1) {
    return (div_u64)(__kf_p0, __kf_p1);
}

struct dma_fence * __kabi_wrap_msm_drm_c0_dma_fence_get_rcu(struct dma_fence * __kf_p0) {
    return (dma_fence_get_rcu)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_dma_fence_put(struct dma_fence * __kf_p0) {
    (dma_fence_put)(__kf_p0);
}

struct drm_plane_state * __kabi_wrap_msm_drm_c0_drm_atomic_get_new_plane_state(const struct drm_atomic_commit * __kf_p0, struct drm_plane * __kf_p1) {
    return (drm_atomic_get_new_plane_state)(__kf_p0, __kf_p1);
}

struct drm_crtc_state * __kabi_wrap_msm_drm_c0_drm_atomic_get_old_crtc_state(const struct drm_atomic_commit * __kf_p0, struct drm_crtc * __kf_p1) {
    return (drm_atomic_get_old_crtc_state)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_drm_c0_drm_connector_index(const struct drm_connector * __kf_p0) {
    return (drm_connector_index)(__kf_p0);
}

u32 __kabi_wrap_msm_drm_c0_drm_connector_mask(const struct drm_connector * __kf_p0) {
    return (drm_connector_mask)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_drm_crtc_helper_add(struct drm_crtc * __kf_p0, const struct drm_crtc_helper_funcs * __kf_p1) {
    (drm_crtc_helper_add)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_msm_drm_c0_drm_crtc_index(const struct drm_crtc * __kf_p0) {
    return (drm_crtc_index)(__kf_p0);
}

u32 __kabi_wrap_msm_drm_c0_drm_encoder_mask(const struct drm_encoder * __kf_p0) {
    return (drm_encoder_mask)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_drm_framebuffer_put(struct drm_framebuffer * __kf_p0) {
    (drm_framebuffer_put)(__kf_p0);
}

u32 __kabi_wrap_msm_drm_c0_drm_plane_mask(const struct drm_plane * __kf_p0) {
    return (drm_plane_mask)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_generic_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (generic_test_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c0_is_qseed3_rev_qseed3lite(struct sde_mdss_cfg * __kf_p0) {
    return (is_qseed3_rev_qseed3lite)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_kstrtou32(const char * __kf_p0, unsigned int __kf_p1, u32 * __kf_p2) {
    return (kstrtou32)(__kf_p0, __kf_p1, __kf_p2);
}

ktime_t __kabi_wrap_msm_drm_c0_ktime_set(const s64 __kf_p0, const unsigned long __kf_p1) {
    return (ktime_set)(__kf_p0, __kf_p1);
}

s64 __kabi_wrap_msm_drm_c0_ktime_to_ms(const ktime_t __kf_p0) {
    return (ktime_to_ms)(__kf_p0);
}

s64 __kabi_wrap_msm_drm_c0_ktime_to_ns(const ktime_t __kf_p0) {
    return (ktime_to_ns)(__kf_p0);
}

s64 __kabi_wrap_msm_drm_c0_ktime_to_us(const ktime_t __kf_p0) {
    return (ktime_to_us)(__kf_p0);
}

s64 __kabi_wrap_msm_drm_c0_ktime_us_delta(const ktime_t __kf_p0, const ktime_t __kf_p1) {
    return (ktime_us_delta)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_list_del_init(struct list_head * __kf_p0) {
    (list_del_init)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_msm_is_mode_seamless(const struct msm_display_mode * __kf_p0) {
    return (msm_is_mode_seamless)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_msm_is_mode_seamless_dms(const struct msm_display_mode * __kf_p0) {
    return (msm_is_mode_seamless_dms)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_msm_is_mode_seamless_dyn_clk(const struct msm_display_mode * __kf_p0) {
    return (msm_is_mode_seamless_dyn_clk)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_msm_is_mode_seamless_poms(const struct msm_display_mode * __kf_p0) {
    return (msm_is_mode_seamless_poms)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_msm_is_mode_seamless_vrr(const struct msm_display_mode * __kf_p0) {
    return (msm_is_mode_seamless_vrr)(__kf_p0);
}

uint64_t __kabi_wrap_msm_drm_c0_msm_property_get_default(struct msm_property_info * __kf_p0, uint32_t __kf_p1) {
    return (msm_property_get_default)(__kf_p0, __kf_p1);
}

struct drm_property * __kabi_wrap_msm_drm_c0_msm_property_index_to_drm_property(struct msm_property_info * __kf_p0, uint32_t __kf_p1) {
    return (msm_property_index_to_drm_property)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_drm_c0_of_fdt_get_ddrtype(void) {
    return (of_fdt_get_ddrtype)();
}

void __kabi_wrap_msm_drm_c0_rcu_read_lock(void) {
    (rcu_read_lock)();
}

void __kabi_wrap_msm_drm_c0_rcu_read_unlock(void) {
    (rcu_read_unlock)();
}

uint64_t __kabi_wrap_msm_drm_c0_sde_connector_get_topology_name(struct drm_connector * __kf_p0) {
    return (sde_connector_get_topology_name)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_connector_is_3d_merge_enabled(struct drm_connector_state * __kf_p0) {
    return (sde_connector_is_3d_merge_enabled)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_connector_is_dualpipe_3d_merge_enabled(struct drm_connector_state * __kf_p0) {
    return (sde_connector_is_dualpipe_3d_merge_enabled)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_connector_is_quadpipe_3d_merge_enabled(struct drm_connector_state * __kf_p0) {
    return (sde_connector_is_quadpipe_3d_merge_enabled)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_sde_crtc_get_ai_scaler_io_res(struct drm_crtc_state * __kf_p0) {
    (sde_crtc_get_ai_scaler_io_res)(__kf_p0);
}

enum sde_crtc_client_type __kabi_wrap_msm_drm_c0_sde_crtc_get_client_type(struct drm_crtc * __kf_p0) {
    return (sde_crtc_get_client_type)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_sde_crtc_get_secure_level(struct drm_crtc * __kf_p0, struct drm_crtc_state * __kf_p1) {
    return (sde_crtc_get_secure_level)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c0_sde_crtc_is_power_on_frame(struct drm_crtc * __kf_p0) {
    return (sde_crtc_is_power_on_frame)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_crtc_state_in_clone_mode(struct drm_encoder * __kf_p0, struct drm_crtc_state * __kf_p1) {
    return (sde_crtc_state_in_clone_mode)(__kf_p0, __kf_p1);
}

struct sde_cesta_client * __kabi_wrap_msm_drm_c0_sde_encoder_get_cesta_client(struct drm_encoder * __kf_p0) {
    return (sde_encoder_get_cesta_client)(__kf_p0);
}

u32 __kabi_wrap_msm_drm_c0_sde_encoder_get_dfps_maxfps(struct drm_encoder * __kf_p0) {
    return (sde_encoder_get_dfps_maxfps)(__kf_p0);
}

struct sde_kms * __kabi_wrap_msm_drm_c0_sde_encoder_get_kms(struct drm_encoder * __kf_p0) {
    return (sde_encoder_get_kms)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_encoder_has_dpu_ctl_op_sync(struct drm_encoder * __kf_p0) {
    return (sde_encoder_has_dpu_ctl_op_sync)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_encoder_is_loopback_display(struct drm_encoder * __kf_p0) {
    return (sde_encoder_is_loopback_display)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_kms_is_cp_operation_allowed(struct sde_kms * __kf_p0) {
    return (sde_kms_is_cp_operation_allowed)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_kms_is_secure_session_inprogress(struct sde_kms * __kf_p0) {
    return (sde_kms_is_secure_session_inprogress)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_kms_power_resource_is_enabled(struct drm_device * __kf_p0) {
    return (sde_kms_power_resource_is_enabled)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_kms_rect_is_equal(struct sde_rect * __kf_p0, struct sde_rect * __kf_p1) {
    return (sde_kms_rect_is_equal)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_msm_drm_c0_sde_kms_rect_is_null(const struct sde_rect * __kf_p0) {
    return (sde_kms_rect_is_null)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_plane_is_cac_enabled(struct sde_plane_state * __kf_p0) {
    return (sde_plane_is_cac_enabled)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_sde_vm_lock(struct sde_kms * __kf_p0) {
    (sde_vm_lock)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_sde_vm_unlock(struct sde_kms * __kf_p0) {
    (sde_vm_unlock)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_seq_puts(struct seq_file * __kf_p0, const char * __kf_p1) {
    (seq_puts)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (set_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_spin_lock(spinlock_t * __kf_p0) {
    (spin_lock)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_spin_unlock(spinlock_t * __kf_p0) {
    (spin_unlock)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_msm_drm_c0_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

struct kernfs_node * __kabi_wrap_msm_drm_c0_sysfs_get_dirent(struct kernfs_node * __kf_p0, const char * __kf_p1) {
    return (sysfs_get_dirent)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_sysfs_notify_dirent(struct kernfs_node * __kf_p0) {
    (sysfs_notify_dirent)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_sysfs_put(struct kernfs_node * __kf_p0) {
    (sysfs_put)(__kf_p0);
}

struct sde_hw_ctl * __kabi_wrap_msm_drm_c0_to_sde_hw_ctl(struct sde_hw_blk_reg_map * __kf_p0) {
    return (to_sde_hw_ctl)(__kf_p0);
}

struct sde_hw_ds * __kabi_wrap_msm_drm_c0_to_sde_hw_ds(struct sde_hw_blk_reg_map * __kf_p0) {
    return (to_sde_hw_ds)(__kf_p0);
}

struct sde_hw_dspp * __kabi_wrap_msm_drm_c0_to_sde_hw_dspp(struct sde_hw_blk_reg_map * __kf_p0) {
    return (to_sde_hw_dspp)(__kf_p0);
}

struct sde_hw_mixer * __kabi_wrap_msm_drm_c0_to_sde_hw_mixer(struct sde_hw_blk_reg_map * __kf_p0) {
    return (to_sde_hw_mixer)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_t36_trace_tracing_mark_write(char __kf_p0, const struct task_struct * __kf_p1, const char * __kf_p2, int __kf_p3) {
    (trace_tracing_mark_write)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_asm_msm_drm_c0_sde_crtc_9(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"sde/sde_crtc.c\"; .popsection; .long 14472b - .; .short 5572; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c0_sde_crtc_10(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"sde/sde_crtc.c\"; .popsection; .long 14472b - .; .short 6180; .short (1 << 0)|((1 << 3) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU sde_crtc | 73 static-inline wrappers | 2 asm helpers | tracepoints=false */
