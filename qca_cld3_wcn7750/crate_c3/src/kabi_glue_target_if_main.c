/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::target_if_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cfr/inc/target_if_cfr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/spectral/target_if_spectral.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/regulatory/inc/target_if_reg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/scan/inc/target_if_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/ftm/inc/target_if_ftm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/dfs/inc/target_if_dfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/p2p/inc/target_if_p2p.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/wifi_pos/inc/target_if_wifi_pos.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/wifi_pos/inc/target_if_wifi_pos_rx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/wifi_pos/inc/target_if_wifi_pos_tx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/tdls/inc/target_if_tdls.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/spatial_reuse/inc/target_if_spatial_reuse.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/green_ap/inc/target_if_green_ap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_deinit_lmac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/service_ready_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cp_stats/inc/target_if_cp_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/crypto/inc/target_if_crypto.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/vdev_mgr/inc/target_if_vdev_mgr_tx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/coex/inc/target_if_coex.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/dcs/inc/target_if_dcs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/gpio/target_if_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/twt/inc/target_if_twt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlo_mgr/inc/target_if_mlo_mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/coap/inc/target_if_coap.h"

int32_t __kabi_wrap_qca_cld3_wcn7750_c3_target_pdev_get_phy_idx(struct target_pdev_info * __kf_p0) {
    return (target_pdev_get_phy_idx)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_num_scan_radio_caps(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_num_scan_radio_caps)(__kf_p0);
}

struct wlan_psoc_host_scan_radio_caps * __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_scan_radio_caps(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_scan_radio_caps)(__kf_p0);
}

struct wlan_psoc_host_service_ext_param * __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_service_ext_param(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_service_ext_param)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_set_preferred_hw_mode(struct target_psoc_info * __kf_p0, uint32_t __kf_p1) {
    (target_psoc_set_preferred_hw_mode)(__kf_p0, __kf_p1);
}

target_pdev_info_t * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_pdev_get_tgt_if_handle(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_tgt_if_handle)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_pdev_set_tgt_if_handle(struct wlan_objmgr_pdev * __kf_p0, target_pdev_info_t * __kf_p1) {
    (wlan_pdev_set_tgt_if_handle)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_set_tgt_if_handle(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1) {
    (wlan_psoc_set_tgt_if_handle)(__kf_p0, __kf_p1);
}

/* TU target_if_main | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
