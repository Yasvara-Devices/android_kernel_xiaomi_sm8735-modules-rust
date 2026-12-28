/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::sde_kms */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_crtc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_fixed.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_panel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_address.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-buf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/memblock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/panel_event_notifier.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_atomic_uapi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/drm/drm_probe_helper.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_drv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_mmu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/msm_gem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dsi/dsi_display.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dsi/dsi_drm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_wb.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_display.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_drm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_mst_drm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/hdmi/hdmi_display.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_core_irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_vbif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_encoder.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_plane.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_disp_print.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_loopback.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware/qcom/qcom_scm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qtee_shmbridge.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gunyah/gh_irq_lend.h"
#define CREATE_TRACE_POINTS
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/smmu-proxy/include/uapi/linux/qti-smmu-proxy.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/smmu-proxy/linux/qti-smmu-proxy.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/mi_disp/mi_dsi_display.h"

bool __kabi_wrap_msm_drm_c0_cpumask_empty(const struct cpumask * __kf_p0) {
    return (cpumask_empty)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_dev_pm_qos_request_active(struct dev_pm_qos_request * __kf_p0) {
    return (dev_pm_qos_request_active)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_dma_coerce_mask_and_coherent(struct device * __kf_p0, u64 __kf_p1) {
    return (dma_coerce_mask_and_coherent)(__kf_p0, __kf_p1);
}

int __kabi_wrap_msm_drm_c0_dma_mapping_error(struct device * __kf_p0, dma_addr_t __kf_p1) {
    return (dma_mapping_error)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_dma_unmap_single_attrs(struct device * __kf_p0, dma_addr_t __kf_p1, size_t __kf_p2, enum dma_data_direction __kf_p3, unsigned long __kf_p4) {
    (dma_unmap_single_attrs)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

uint32_t __kabi_wrap_msm_drm_c0_drm_crtc_mask(const struct drm_crtc * __kf_p0) {
    return (drm_crtc_mask)(__kf_p0);
}

uint32_t __kabi_wrap_msm_drm_c0_drm_framebuffer_read_refcount(const struct drm_framebuffer * __kf_p0) {
    return (drm_framebuffer_read_refcount)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_free_reserved_page(struct page * __kf_p0) {
    (free_reserved_page)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_list_move_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_move_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_list_splice(const struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_splice)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_msm_kms_init(struct msm_kms * __kf_p0, const struct msm_kms_funcs * __kf_p1) {
    (msm_kms_init)(__kf_p0, __kf_p1);
}

struct device_node * __kabi_wrap_msm_drm_c0_of_find_node_by_path(const char * __kf_p0) {
    return (of_find_node_by_path)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_of_property_count_u64_elems(const struct device_node * __kf_p0, const char * __kf_p1) {
    return (of_property_count_u64_elems)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_pm_runtime_get_noresume(struct device * __kf_p0) {
    (pm_runtime_get_noresume)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_pm_runtime_suspended(struct device * __kf_p0) {
    return (pm_runtime_suspended)(__kf_p0);
}

resource_size_t __kabi_wrap_msm_drm_c0_resource_size(const struct resource * __kf_p0) {
    return (resource_size)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_sde_crtc_request_frame_reset(struct drm_crtc * __kf_p0, struct drm_encoder * __kf_p1) {
    return (sde_crtc_request_frame_reset)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_sde_crtc_set_needs_hw_reset(struct drm_crtc * __kf_p0) {
    (sde_crtc_set_needs_hw_reset)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_hw_sspp_multirect_enabled(const struct sde_sspp_cfg * __kf_p0) {
    return (sde_hw_sspp_multirect_enabled)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_kms_is_suspend_blocked(struct drm_device * __kf_p0) {
    return (sde_kms_is_suspend_blocked)(__kf_p0);
}

struct sde_vm_ops * __kabi_wrap_msm_drm_c0_sde_vm_get_ops(struct sde_kms * __kf_p0) {
    return (sde_vm_get_ops)(__kf_p0);
}

bool __kabi_wrap_msm_drm_c0_sde_vm_is_enabled(struct sde_kms * __kf_p0) {
    return (sde_vm_is_enabled)(__kf_p0);
}

void __kabi_wrap_msm_drm_c0_set_dma_ops(struct device * __kf_p0, const struct dma_map_ops * __kf_p1) {
    (set_dma_ops)(__kf_p0, __kf_p1);
}

phys_addr_t __kabi_wrap_msm_drm_c0_virt_to_phys(const volatile void * __kf_p0) {
    return (virt_to_phys)(__kf_p0);
}

dma_addr_t __kabi_wrap_msm_drm_c0_t46_dma_map_single_attrs(struct device * __kf_p0, void * __kf_p1, size_t __kf_p2, enum dma_data_direction __kf_p3, unsigned long __kf_p4) {
    return (dma_map_single_attrs)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_msm_drm_c0_t46_trace_tracing_mark_write(char __kf_p0, const struct task_struct * __kf_p1, const char * __kf_p2, int __kf_p3) {
    (trace_tracing_mark_write)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_asm_msm_drm_c0_sde_kms_18(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"sde/sde_kms.c\"; .popsection; .long 14472b - .; .short 3252; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c0_sde_kms_19(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"sde/sde_kms.c\"; .popsection; .long 14472b - .; .short 4464; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_drm_c0_sde_kms_20(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"sde/sde_kms.c\"; .popsection; .long 14472b - .; .short 4865; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU sde_kms | 26 static-inline wrappers | 3 asm helpers | tracepoints=true */
