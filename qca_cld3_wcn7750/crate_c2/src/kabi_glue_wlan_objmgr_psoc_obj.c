/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_objmgr_psoc_obj */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_global_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_psoc_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_peer_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_global_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_psoc_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_pdev_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_vdev_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_list_destroy(qdf_list_t * __kf_p0) {
    (qdf_list_destroy)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_pdev_id(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_pdev_id)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_print_psoc_info(struct wlan_objmgr_psoc * __kf_p0) {
    (wlan_print_psoc_info)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_obj_lock(struct wlan_objmgr_psoc * __kf_p0) {
    (wlan_psoc_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_obj_unlock(struct wlan_objmgr_psoc * __kf_p0) {
    (wlan_psoc_obj_unlock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_set_dev_type(struct wlan_objmgr_psoc * __kf_p0, WLAN_DEV_TYPE __kf_p1) {
    (wlan_psoc_set_dev_type)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_set_nif_phy_version(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    (wlan_psoc_set_nif_phy_version)(__kf_p0, __kf_p1);
}

const char * __kabi_wrap_qca_cld3_wcn7750_c2_t51_string_from_dbgid(wlan_objmgr_ref_dbgid __kf_p0) {
    return (string_from_dbgid)(__kf_p0);
}

/* TU wlan_objmgr_psoc_obj | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
