/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_driver_ops */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pci.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/hif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/epping/inc/epping_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_napi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/qwlan_version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/bmi/inc/bmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_bus.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_driver_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/suspend.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_hang_event_notifier.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_thermal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_ssr_driver_dump.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_ioctl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_wondertap.h"

int __kabi_wrap_qca_cld3_wcn7750_c0_cdp_rx_get_pending(ol_txrx_soc_handle __kf_p0) {
    return (cdp_rx_get_pending)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_cds_is_driver_in_bad_state(void) {
    return (cds_is_driver_in_bad_state)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_cds_is_driver_unloading(void) {
    return (cds_is_driver_unloading)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_cds_is_load_or_unload_in_progress(void) {
    return (cds_is_load_or_unload_in_progress)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_cds_is_target_ready(void) {
    return (cds_is_target_ready)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cds_set_driver_in_bad_state(uint8_t __kf_p0) {
    (cds_set_driver_in_bad_state)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cds_set_driver_loaded(uint8_t __kf_p0) {
    (cds_set_driver_loaded)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cds_set_load_in_progress(uint8_t __kf_p0) {
    (cds_set_load_in_progress)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cds_set_recovery_in_progress(uint8_t __kf_p0) {
    (cds_set_recovery_in_progress)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cds_set_target_ready(uint8_t __kf_p0) {
    (cds_set_target_ready)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cds_set_unload_in_progress(uint8_t __kf_p0) {
    (cds_set_unload_in_progress)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_dump_log_buffer(void * __kf_p0, int (*__kf_p1)(void *, const char *, ...)) {
    (hdd_dump_log_buffer)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hif_display_latest_desc_hist(struct hif_opaque_softc * __kf_p0) {
    (hif_display_latest_desc_hist)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hif_system_pm_set_state_on(struct hif_opaque_softc * __kf_p0) {
    (hif_system_pm_set_state_on)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hif_system_pm_set_state_resuming(struct hif_opaque_softc * __kf_p0) {
    (hif_system_pm_set_state_resuming)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hif_system_pm_set_state_suspended(struct hif_opaque_softc * __kf_p0) {
    (hif_system_pm_set_state_suspended)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_pld_is_low_power_mode(struct device * __kf_p0) {
    return (pld_is_low_power_mode)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_preempt_count(void) {
    return (preempt_count)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_dma_invalid_buf_free(void * __kf_p0, uint8_t __kf_p1) {
    (qdf_dma_invalid_buf_free)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_dma_invalid_buf_list_init(void) {
    (qdf_dma_invalid_buf_list_init)();
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c0_qdf_get_log_timestamp_usecs(void) {
    return (qdf_get_log_timestamp_usecs)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_nbuf_deinit_replenish_timer(void) {
    (qdf_nbuf_deinit_replenish_timer)();
}

void __kabi_wrap_qca_cld3_wcn7750_c0_qdf_set_smmu_fault_state(bool __kf_p0) {
    (qdf_set_smmu_fault_state)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_is_ready(void) {
    return (ucfg_ipa_is_ready)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_is_tx_pending(struct wlan_objmgr_pdev * __kf_p0) {
    return (ucfg_ipa_is_tx_pending)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_wondertap_register_ops(struct device * __kf_p0) {
    return (wlan_hdd_wondertap_register_ops)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_wondertap_unregister_ops(struct device * __kf_p0, bool __kf_p1) {
    (wlan_hdd_wondertap_unregister_ops)(__kf_p0, __kf_p1);
}

/* TU wlan_hdd_driver_ops | 27 static-inline wrappers | 0 asm helpers | tracepoints=false */
