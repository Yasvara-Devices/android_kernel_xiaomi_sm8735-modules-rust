/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::cds_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/sir_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sme/inc/sme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/mac_init_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/common/inc/wlan_qct_sys.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/src/i_cds_packet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/scheduler/inc/scheduler_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/bmi/inc/bmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/bmi/inc/ol_fw.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/pktlog/include/pktlog_ac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cmn_reg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/init_deinit/dispatcher/inc/dispatcher_init_deinit.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_host_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/ocb/dispatcher/inc/wlan_ocb_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/dp/inc/target_if_dp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/qwlan_version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_prealloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c2_bmi_cleanup(struct ol_context * __kf_p0) {
    (bmi_cleanup)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_bmi_done(struct ol_context * __kf_p0) {
    return (bmi_done)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_bmi_download_firmware(struct ol_context * __kf_p0) {
    return (bmi_download_firmware)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_bmi_target_ready(struct hif_opaque_softc * __kf_p0, void * __kf_p1) {
    (bmi_target_ready)(__kf_p0, __kf_p1);
}

struct cdp_cfg * __kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfg_attach(ol_txrx_soc_handle __kf_p0, qdf_device_t __kf_p1, void * __kf_p2) {
    return (cdp_cfg_attach)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfg_get(ol_txrx_soc_handle __kf_p0, enum cdp_dp_cfg __kf_p1) {
    return (cdp_cfg_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfg_set_flow_control_parameters(ol_txrx_soc_handle __kf_p0, struct cdp_cfg * __kf_p1, void * __kf_p2) {
    (cdp_cfg_set_flow_control_parameters)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfg_set_flow_steering(ol_txrx_soc_handle __kf_p0, struct cdp_cfg * __kf_p1, uint8_t __kf_p2) {
    (cdp_cfg_set_flow_steering)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfg_set_packet_log_enabled(ol_txrx_soc_handle __kf_p0, struct cdp_cfg * __kf_p1, uint8_t __kf_p2) {
    (cdp_cfg_set_packet_log_enabled)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfg_set_ptp_rx_opt_enabled(ol_txrx_soc_handle __kf_p0, struct cdp_cfg * __kf_p1, uint8_t __kf_p2) {
    (cdp_cfg_set_ptp_rx_opt_enabled)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_cfg_set_rx_fwd_disabled(ol_txrx_soc_handle __kf_p0, struct cdp_cfg * __kf_p1, uint8_t __kf_p2) {
    (cdp_cfg_set_rx_fwd_disabled)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_cdp_host_get_vdev_stats(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, struct cdp_vdev_stats * __kf_p2, bool __kf_p3) {
    return (cdp_host_get_vdev_stats)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_pdev_deinit(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, int __kf_p2) {
    (cdp_pdev_deinit)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_cdp_pdev_init(ol_txrx_soc_handle __kf_p0, HTC_HANDLE __kf_p1, qdf_device_t __kf_p2, uint8_t __kf_p3) {
    return (cdp_pdev_init)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c2_cdp_pdev_post_attach(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (cdp_pdev_post_attach)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_pdev_pre_detach(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, int __kf_p2) {
    (cdp_pdev_pre_detach)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_pkt_log_con_service(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, void * __kf_p2) {
    (cdp_pkt_log_con_service)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_pkt_log_exit(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    (cdp_pkt_log_exit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_set_rtpm_tput_policy_requirement(ol_txrx_soc_handle __kf_p0, bool __kf_p1) {
    (cdp_set_rtpm_tput_policy_requirement)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_cdp_txrx_intr_attach(ol_txrx_soc_handle __kf_p0) {
    return (cdp_txrx_intr_attach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cdp_txrx_intr_detach(ol_txrx_soc_handle __kf_p0) {
    (cdp_txrx_intr_detach)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_cds_close_rx_thread(void) {
    return (cds_close_rx_thread)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_cds_is_driver_in_bad_state(void) {
    return (cds_is_driver_in_bad_state)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_cds_is_driver_recovering(void) {
    return (cds_is_driver_recovering)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_cds_is_driver_state_module_stop(void) {
    return (cds_is_driver_state_module_stop)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_cds_is_driver_unloading(void) {
    return (cds_is_driver_unloading)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_cds_is_load_or_unload_in_progress(void) {
    return (cds_is_load_or_unload_in_progress)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_cds_is_packet_log_enabled(void) {
    return (cds_is_packet_log_enabled)();
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cds_set_assert_target_in_progress(bool __kf_p0) {
    (cds_set_assert_target_in_progress)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_cds_set_recovery_in_progress(uint8_t __kf_p0) {
    (cds_set_recovery_in_progress)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_hdd_enable_fastpath(struct hdd_context * __kf_p0, void * __kf_p1) {
    (hdd_enable_fastpath)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_ol_target_failure(void * __kf_p0, QDF_STATUS __kf_p1) {
    (ol_target_failure)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_qdf_create_work(qdf_handle_t __kf_p0, qdf_work_t * __kf_p1, void (*__kf_p2)(void *), void * __kf_p3) {
    return (qdf_create_work)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

qdf_workqueue_t * __kabi_wrap_qca_cld3_wcn7750_c2_qdf_create_workqueue(char * __kf_p0) {
    return (qdf_create_workqueue)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_destroy_workqueue(qdf_handle_t __kf_p0, qdf_workqueue_t * __kf_p1) {
    (qdf_destroy_workqueue)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_flush_work(qdf_work_t * __kf_p0) {
    (qdf_flush_work)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_flush_workqueue(qdf_handle_t __kf_p0, qdf_workqueue_t * __kf_p1) {
    (qdf_flush_workqueue)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_qdf_get_ipa_smmu_enabled(void) {
    return (qdf_get_ipa_smmu_enabled)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_qdf_queue_work(qdf_handle_t __kf_p0, qdf_workqueue_t * __kf_p1, qdf_work_t * __kf_p2) {
    return (qdf_queue_work)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_trace_dump_all(void * __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2, uint32_t __kf_p3, uint32_t __kf_p4) {
    (qdf_trace_dump_all)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_ucfg_ipa_uc_is_enabled(void) {
    return (ucfg_ipa_uc_is_enabled)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_ucfg_mlme_set_sap_max_peers(struct wlan_objmgr_psoc * __kf_p0, int __kf_p1) {
    return (ucfg_mlme_set_sap_max_peers)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_ucfg_ocb_set_txrx_pdev_id(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1) {
    return (ucfg_ocb_set_txrx_pdev_id)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_ucfg_ocb_update_dp_handle(struct wlan_objmgr_psoc * __kf_p0, void * __kf_p1) {
    return (ucfg_ocb_update_dp_handle)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_set_dp_handle(struct wlan_objmgr_psoc * __kf_p0, void * __kf_p1) {
    (wlan_psoc_set_dp_handle)(__kf_p0, __kf_p1);
}

/* TU cds_api | 45 static-inline wrappers | 0 asm helpers | tracepoints=false */
