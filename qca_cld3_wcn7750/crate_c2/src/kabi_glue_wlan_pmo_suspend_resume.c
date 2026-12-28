/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_pmo_suspend_resume */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_wow.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_lphb.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_hw_filter.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_suspend_resume.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/hif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_static_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_bus.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/target_type.h"

bool __kabi_wrap_qca_cld3_wcn7750_c2_cdp_display_txrx_hw_info(ol_txrx_soc_handle __kf_p0) {
    return (cdp_display_txrx_hw_info)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_cdp_drain_txrx(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (cdp_drain_txrx)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_fc_vdev_unpause(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3) {
    (cdp_fc_vdev_unpause)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_process_target_suspend_req(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    (cdp_process_target_suspend_req)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_process_wow_ack_rsp(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    (cdp_process_wow_ack_rsp)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_cdp_rx_get_pending(ol_txrx_soc_handle __kf_p0) {
    return (cdp_rx_get_pending)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_hif_display_latest_desc_hist(struct hif_opaque_softc * __kf_p0) {
    (hif_display_latest_desc_hist)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_hif_latency_detect_timer_start(struct hif_opaque_softc * __kf_p0) {
    (hif_latency_detect_timer_start)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_hif_latency_detect_timer_stop(struct hif_opaque_softc * __kf_p0) {
    (hif_latency_detect_timer_stop)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_get_wow_initial_wake_up(struct pmo_psoc_priv_obj * __kf_p0) {
    return (pmo_core_get_wow_initial_wake_up)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_get_wow_nack(struct pmo_psoc_priv_obj * __kf_p0) {
    return (pmo_core_get_wow_nack)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_get_wow_reason_code(struct pmo_psoc_priv_obj * __kf_p0) {
    return (pmo_core_get_wow_reason_code)(__kf_p0);
}

enum pmo_wow_state __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_get_wow_state(struct pmo_psoc_priv_obj * __kf_p0) {
    return (pmo_core_get_wow_state)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_is_wow_enabled(struct pmo_psoc_priv_obj * __kf_p0) {
    return (pmo_core_is_wow_enabled)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_psoc_get_dp_handle(struct wlan_objmgr_psoc * __kf_p0) {
    return (pmo_core_psoc_get_dp_handle)(__kf_p0);
}

void * __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_psoc_get_htc_handle(struct wlan_objmgr_psoc * __kf_p0) {
    return (pmo_core_psoc_get_htc_handle)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_set_wow_nack(struct pmo_psoc_priv_obj * __kf_p0, bool __kf_p1, uint16_t __kf_p2) {
    (pmo_core_set_wow_nack)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_update_wow_enable(struct pmo_psoc_priv_obj * __kf_p0, bool __kf_p1) {
    (pmo_core_update_wow_enable)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_update_wow_enable_cmd_sent(struct pmo_psoc_priv_obj * __kf_p0, bool __kf_p1) {
    (pmo_core_update_wow_enable_cmd_sent)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_update_wow_initial_wake_up(struct pmo_psoc_priv_obj * __kf_p0, int __kf_p1) {
    (pmo_core_update_wow_initial_wake_up)(__kf_p0, __kf_p1);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_get_pause_bitmap(struct pmo_psoc_priv_obj * __kf_p0, uint8_t __kf_p1) {
    return (pmo_core_vdev_get_pause_bitmap)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_get_restore_dtim(struct wlan_objmgr_vdev * __kf_p0) {
    return (pmo_core_vdev_get_restore_dtim)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_set_moddtim_user(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    (pmo_core_vdev_set_moddtim_user)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_set_moddtim_user_active(struct wlan_objmgr_vdev * __kf_p0, bool __kf_p1) {
    (pmo_core_vdev_set_moddtim_user_active)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_set_moddtim_user_enabled(struct wlan_objmgr_vdev * __kf_p0, bool __kf_p1) {
    (pmo_core_vdev_set_moddtim_user_enabled)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_pmo_core_vdev_set_restore_dtim(struct wlan_objmgr_vdev * __kf_p0, bool __kf_p1) {
    (pmo_core_vdev_set_restore_dtim)(__kf_p0, __kf_p1);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c2_qdf_get_log_timestamp_usecs(void) {
    return (qdf_get_log_timestamp_usecs)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_ucfg_mlme_get_listen_interval(struct wlan_objmgr_psoc * __kf_p0, int * __kf_p1) {
    return (ucfg_mlme_get_listen_interval)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_ucfg_mlme_set_sap_listen_interval(struct wlan_objmgr_psoc * __kf_p0, int __kf_p1) {
    return (ucfg_mlme_set_sap_listen_interval)(__kf_p0, __kf_p1);
}

/* TU wlan_pmo_suspend_resume | 29 static-inline wrappers | 0 asm helpers | tracepoints=false */
