/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_objmgr_pdev_obj */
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
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"

int32_t __kabi_wrap_qca_cld3_wcn7750_c2_qdf_atomic_dec_and_test(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_dec_and_test)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_list_create(__qdf_list_t * __kf_p0, uint32_t __kf_p1) {
    (qdf_list_create)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_notify_destroy(void * __kf_p0, enum wlan_objmgr_obj_type __kf_p1) {
    (wlan_objmgr_notify_destroy)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_notify_log_delete(void * __kf_p0, enum wlan_objmgr_obj_type __kf_p1) {
    (wlan_objmgr_notify_log_delete)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_init_mlo_bridge_vdev_count(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_init_mlo_bridge_vdev_count)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_init_mlo_vdev_count(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_pdev_init_mlo_vdev_count)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_set_psoc(struct wlan_objmgr_pdev * __kf_p0, struct wlan_objmgr_psoc * __kf_p1) {
    (wlan_pdev_set_psoc)(__kf_p0, __kf_p1);
}

struct wlan_objmgr_vdev * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_vdev_list_peek_head(qdf_list_t * __kf_p0) {
    return (wlan_pdev_vdev_list_peek_head)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_print_pdev_info(struct wlan_objmgr_pdev * __kf_p0) {
    (wlan_print_pdev_info)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_max_peer_count(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_max_peer_count)(__kf_p0);
}

struct wlan_objmgr_vdev * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_get_next_vdev_of_pdev(qdf_list_t * __kf_p0, struct wlan_objmgr_vdev * __kf_p1) {
    return (wlan_vdev_get_next_vdev_of_pdev)(__kf_p0, __kf_p1);
}

/* TU wlan_objmgr_pdev_obj | 11 static-inline wrappers | 0 asm helpers | tracepoints=false */
