/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::target_if_vdev_mgr_rx_ops */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/vdev_mgr/inc/target_if_vdev_mgr_rx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/vdev_mgr/inc/target_if_vdev_mgr_tx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_vdev_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/psoc/inc/target_if_psoc_wake_lock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/connection_mgr/inc/target_if_cm_roam_offload.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/psoc/inc/target_if_psoc_timer_tx_ops.h"

bool __kabi_wrap_qca_cld3_wcn7750_c4___qdf_test_bit(unsigned int __kf_p0, unsigned long * __kf_p1) {
    return (__qdf_test_bit)(__kf_p0, __kf_p1);
}

wmi_unified_t __kabi_wrap_qca_cld3_wcn7750_c4_get_wmi_unified_hdl_from_psoc(struct wlan_objmgr_psoc * __kf_p0) {
    return (get_wmi_unified_hdl_from_psoc)(__kf_p0);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_get_log_timestamp(void) {
    return (qdf_get_log_timestamp)();
}

int __kabi_wrap_qca_cld3_wcn7750_c4_target_if_csa_switch_count_status(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1, struct pdev_csa_switch_count_status __kf_p2) {
    return (target_if_csa_switch_count_status)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_target_if_vdev_mgr_is_panic_allowed(void) {
    return (target_if_vdev_mgr_is_panic_allowed)();
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_get_max_vdev_count(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_max_vdev_count)(__kf_p0);
}

enum QDF_OPMODE __kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_mlme_get_opmode(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_opmode)(__kf_p0);
}

char * __kabi_wrap_qca_cld3_wcn7750_c4_t2_string_from_rsp_bit(enum wlan_vdev_mgr_tgt_if_rsp_bit __kf_p0) {
    return (string_from_rsp_bit)(__kf_p0);
}

/* TU target_if_vdev_mgr_rx_ops | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
