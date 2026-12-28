/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_scan_cache_db */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_status.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_psoc_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/core/src/wlan_scan_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/core/src/wlan_scan_cache_db_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/wlan_reg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/src/wlan_crypto_def_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/inc/wlan_crypto_global_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_bss_score_param.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/action_oui/core/inc/wlan_action_oui_main.h"

bool __kabi_wrap_qca_cld3_wcn7750_c1_util_is_ssid_match(struct wlan_ssid * __kf_p0, struct wlan_ssid * __kf_p1) {
    return (util_is_ssid_match)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_add_hidden_ssid(struct wlan_objmgr_pdev * __kf_p0, qdf_nbuf_t __kf_p1) {
    return (util_scan_add_hidden_ssid)(__kf_p0, __kf_p1);
}

struct scan_cache_entry * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_copy_cache_entry(struct scan_cache_entry * __kf_p0) {
    return (util_scan_copy_cache_entry)(__kf_p0);
}

qdf_time_t __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_age(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_age)(__kf_p0);
}

struct wlan_country_ie * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_country(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_country)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_ds_param(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_ds_param)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_heop(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_heop)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_htinfo(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_htinfo)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_rsn(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_rsn)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_rsnxe(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_rsnxe)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_entry_vhtop(struct scan_cache_entry * __kf_p0) {
    return (util_scan_entry_vhtop)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c1_util_scan_get_ml_info(struct scan_cache_entry * __kf_p0, char * __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3) {
    return (util_scan_get_ml_info)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

struct scan_dbs * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdev_get_scan_db(struct wlan_objmgr_psoc * __kf_p0, struct wlan_objmgr_pdev * __kf_p1) {
    return (wlan_pdev_get_scan_db)(__kf_p0, __kf_p1);
}

struct scan_dbs * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdevid_get_scan_db(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1) {
    return (wlan_pdevid_get_scan_db)(__kf_p0, __kf_p1);
}

struct wlan_scan_obj * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_psoc_get_scan_obj_fl(struct wlan_objmgr_psoc * __kf_p0, const char * __kf_p1, uint32_t __kf_p2) {
    return (wlan_psoc_get_scan_obj_fl)(__kf_p0, __kf_p1, __kf_p2);
}

struct scan_default_params * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_psoc_get_def_params(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_scan_psoc_get_def_params)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_vdev_get_pdev_id(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_scan_vdev_get_pdev_id)(__kf_p0);
}

struct wlan_scan_obj * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_scan_obj(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_scan_obj)(__kf_p0);
}

/* TU wlan_scan_cache_db | 18 static-inline wrappers | 0 asm helpers | tracepoints=false */
