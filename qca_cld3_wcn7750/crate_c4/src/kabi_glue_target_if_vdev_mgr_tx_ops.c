/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::target_if_vdev_mgr_tx_ops */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_deinit_lmac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/vdev_mgr/inc/target_if_vdev_mgr_tx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/vdev_mgr/inc/target_if_vdev_mgr_rx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_vdev_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/psoc/inc/target_if_psoc_timer_tx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/psoc/inc/target_if_psoc_wake_lock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_api.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_cdp_txrx_set_vdev_param(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, enum cdp_vdev_param_type __kf_p2, cdp_config_param_type __kf_p3) {
    return (cdp_txrx_set_vdev_param)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

wmi_unified_t __kabi_wrap_qca_cld3_wcn7750_c4_get_wmi_unified_hdl_from_pdev(struct wlan_objmgr_pdev * __kf_p0) {
    return (get_wmi_unified_hdl_from_pdev)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_set_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    (qdf_atomic_set_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_test_and_clear_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    return (qdf_atomic_test_and_clear_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_test_and_set_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    return (qdf_atomic_test_and_set_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_test_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    return (qdf_atomic_test_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_timer_start(qdf_timer_t * __kf_p0, int __kf_p1) {
    (qdf_timer_start)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_timer_stop(qdf_timer_t * __kf_p0) {
    return (qdf_timer_stop)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_target_if_vdev_mgr_assert_mgmt(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1) {
    (target_if_vdev_mgr_assert_mgmt)(__kf_p0, __kf_p1);
}

struct wlan_lmac_if_mlme_rx_ops * __kabi_wrap_qca_cld3_wcn7750_c4_target_if_vdev_mgr_get_rx_ops(struct wlan_objmgr_psoc * __kf_p0) {
    return (target_if_vdev_mgr_get_rx_ops)(__kf_p0);
}

struct wlan_lmac_if_mlme_tx_ops * __kabi_wrap_qca_cld3_wcn7750_c4_target_if_vdev_mgr_get_tx_ops(struct wlan_objmgr_psoc * __kf_p0) {
    return (target_if_vdev_mgr_get_tx_ops)(__kf_p0);
}

struct wlan_lmac_if_mlme_tx_ops * __kabi_wrap_qca_cld3_wcn7750_c4_wlan_mlme_get_lmac_tx_ops(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_mlme_get_lmac_tx_ops)(__kf_p0);
}

struct wlan_objmgr_psoc * __kabi_wrap_qca_cld3_wcn7750_c4_wlan_pdev_get_psoc(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_psoc)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_get_dp_handle(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_dp_handle)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_get_id(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_id)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_get_id(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_id)(__kf_p0);
}

struct wlan_objmgr_pdev * __kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_get_pdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_pdev)(__kf_p0);
}

struct wlan_objmgr_psoc * __kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_get_psoc(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_psoc)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_is_mlo_ap_with_multi_vdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_is_mlo_ap_with_multi_vdev)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_mlme_get_macaddr(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_macaddr)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_wlan_vdev_mlme_is_mlo_link_switch_in_progress(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_link_switch_in_progress)(__kf_p0);
}

char * __kabi_wrap_qca_cld3_wcn7750_c4_t1_string_from_rsp_bit(enum wlan_vdev_mgr_tgt_if_rsp_bit __kf_p0) {
    return (string_from_rsp_bit)(__kf_p0);
}

/* TU target_if_vdev_mgr_tx_ops | 22 static-inline wrappers | 0 asm helpers | tracepoints=false */
