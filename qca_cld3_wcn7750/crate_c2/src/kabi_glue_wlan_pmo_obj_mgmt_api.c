/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_pmo_obj_mgmt_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/inc/wlan_pmo_obj_mgmt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/inc/wlan_pmo_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_static_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/pmo/inc/target_if_pmo.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_get_ps_params(struct wlan_objmgr_vdev * __kf_p0, struct pmo_ps_params * __kf_p1) {
    return (pmo_core_vdev_get_ps_params)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_set_ps_params(struct wlan_objmgr_vdev * __kf_p0, struct pmo_ps_params * __kf_p1) {
    (pmo_core_vdev_set_ps_params)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_pmo_enable_ssr_on_page_fault(struct wlan_objmgr_psoc * __kf_p0) {
    return (pmo_enable_ssr_on_page_fault)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_pmo_no_op_on_page_fault(struct wlan_objmgr_psoc * __kf_p0) {
    return (pmo_no_op_on_page_fault)(__kf_p0);
}

/* TU wlan_pmo_obj_mgmt_api | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
