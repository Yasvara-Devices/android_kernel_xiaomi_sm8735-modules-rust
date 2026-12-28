/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::init_deinit_lmac */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_status.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_psoc_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_deinit_lmac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"

void * __kabi_wrap_qca_cld3_wcn7750_c3_target_pdev_get_feature_ptr(struct target_pdev_info * __kf_p0) {
    return (target_pdev_get_feature_ptr)(__kf_p0);
}

struct wmi_unified * __kabi_wrap_qca_cld3_wcn7750_c3_target_pdev_get_wmi_handle(struct target_pdev_info * __kf_p0) {
    return (target_pdev_get_wmi_handle)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_feature_ptr(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_feature_ptr)(__kf_p0);
}

struct hif_opaque_softc * __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_hif_hdl(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_hif_hdl)(__kf_p0);
}

HTC_HANDLE __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_htc_hdl(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_htc_hdl)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_preferred_hw_mode(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_preferred_hw_mode)(__kf_p0);
}

struct wlan_psoc_target_capability_info * __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_target_caps(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_target_caps)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_target_rev(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_target_rev)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_target_type(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_target_type)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_target_ver(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_target_ver)(__kf_p0);
}

target_resource_config * __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_wlan_res_cfg(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_wlan_res_cfg)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_set_htc_hdl(struct target_psoc_info * __kf_p0, HTC_HANDLE __kf_p1) {
    (target_psoc_set_htc_hdl)(__kf_p0, __kf_p1);
}

/* TU init_deinit_lmac | 12 static-inline wrappers | 0 asm helpers | tracepoints=false */
