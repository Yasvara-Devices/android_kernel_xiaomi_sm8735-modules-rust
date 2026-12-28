/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_dfs_tgt_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_init_deinit_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/global_umac_dispatcher/lmac_if/inc/wlan_lmac_if_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_zero_cac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/dfs_process_radar_found_ind.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_ucfg_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_get_radars(struct wlan_dfs * __kf_p0) {
    (dfs_get_radars)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_is_radar_enabled(struct wlan_dfs * __kf_p0, int * __kf_p1) {
    (dfs_is_radar_enabled)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_process_phyerr_filter_offload(struct wlan_dfs * __kf_p0, struct radar_event_info * __kf_p1) {
    (dfs_process_phyerr_filter_offload)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_radar_enable(struct wlan_dfs * __kf_p0, int __kf_p1, uint32_t __kf_p2) {
    (dfs_radar_enable)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_dfs_translate_radar_params(struct wlan_dfs * __kf_p0, struct radar_found_info * __kf_p1) {
    (dfs_translate_radar_params)(__kf_p0, __kf_p1);
}

/* TU wlan_dfs_tgt_api | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
