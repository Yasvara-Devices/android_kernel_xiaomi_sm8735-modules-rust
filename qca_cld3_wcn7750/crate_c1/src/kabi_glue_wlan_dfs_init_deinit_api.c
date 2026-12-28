/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_dfs_init_deinit_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_init_deinit_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_lmac_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/inc/wlan_serialization_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_zero_cac.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_dfs_agile_sm_create(struct dfs_soc_priv_obj * __kf_p0) {
    return (dfs_agile_sm_create)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_dfs_agile_sm_destroy(struct dfs_soc_priv_obj * __kf_p0) {
    return (dfs_agile_sm_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_agile_soc_obj_init(struct wlan_dfs * __kf_p0, struct wlan_objmgr_psoc * __kf_p1) {
    (dfs_agile_soc_obj_init)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_create_punc_sm(struct wlan_dfs * __kf_p0) {
    (dfs_create_punc_sm)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_destroy_punc_sm(struct wlan_dfs * __kf_p0) {
    (dfs_destroy_punc_sm)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c1_dfs_is_ap_cac_timer_running(struct wlan_dfs * __kf_p0) {
    return (dfs_is_ap_cac_timer_running)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_rcac_timer_deinit(struct dfs_soc_priv_obj * __kf_p0) {
    (dfs_rcac_timer_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_rcac_timer_init(struct dfs_soc_priv_obj * __kf_p0) {
    (dfs_rcac_timer_init)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_reg_is_range_only6g(qdf_freq_t __kf_p0, qdf_freq_t __kf_p1) {
    return (wlan_reg_is_range_only6g)(__kf_p0, __kf_p1);
}

/* TU wlan_dfs_init_deinit_api | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
