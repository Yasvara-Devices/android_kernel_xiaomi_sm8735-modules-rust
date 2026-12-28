/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::sap_module */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sme/inc/sme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sap/src/sap_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sme/inc/sme_inside.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/src/cds_ieee80211_common_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/crypto/inc/wlan_cfg80211_crypto.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_global_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pre_cac/dispatcher/inc/wlan_pre_cac_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_regulatory.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pre_cac/dispatcher/inc/wlan_dnw_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c1_cds_is_driver_recovering(void) {
    return (cds_is_driver_recovering)();
}

int __kabi_wrap_qca_cld3_wcn7750_c1_pld_get_wlan_unsafe_channel(struct device * __kf_p0, u16 * __kf_p1, u16 * __kf_p2, u16 __kf_p3) {
    return (pld_get_wlan_unsafe_channel)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_pld_get_wlan_unsafe_channel_sap(struct device * __kf_p0, struct pld_ch_avoid_ind_type * __kf_p1) {
    return (pld_get_wlan_unsafe_channel_sap)(__kf_p0, __kf_p1);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_dec_and_test(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_dec_and_test)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_inc(qdf_atomic_t * __kf_p0) {
    (qdf_atomic_inc)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_qdf_atomic_init(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_init)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_acs_early_terminate_status(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_acs_early_terminate_status)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_acs_linear_bss_status(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_acs_linear_bss_status)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_acs_linear_rssi_status(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_acs_linear_rssi_status)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_acs_rssi_threshold_score(struct wlan_objmgr_psoc * __kf_p0, int16_t * __kf_p1) {
    return (ucfg_mlme_get_acs_rssi_threshold_score)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_acs_same_chan_weight_rand_status(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_acs_same_chan_weight_rand_status)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_acs_wifi_non_wifi_load_status(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_acs_wifi_non_wifi_load_status)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_auto_channel_weight(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_get_auto_channel_weight)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_pref_chan_location(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_get_pref_chan_location)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_sap_channel_switch_mode(struct wlan_objmgr_psoc * __kf_p0, bool * __kf_p1) {
    return (ucfg_mlme_get_sap_channel_switch_mode)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_sap_chn_switch_bcn_count(struct wlan_objmgr_psoc * __kf_p0, int * __kf_p1) {
    return (ucfg_mlme_get_sap_chn_switch_bcn_count)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_ucfg_mlme_get_sap_reduces_beacon_interval(struct wlan_objmgr_psoc * __kf_p0, int * __kf_p1) {
    return (ucfg_mlme_get_sap_reduces_beacon_interval)(__kf_p0, __kf_p1);
}

/* TU sap_module | 17 static-inline wrappers | 0 asm helpers | tracepoints=false */
