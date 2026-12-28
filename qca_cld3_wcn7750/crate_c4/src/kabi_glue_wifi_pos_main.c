/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::wifi_pos_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/global_umac_dispatcher/lmac_if/inc/wlan_lmac_if_def.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/wifi_pos/inc/target_if_wifi_pos.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/src/wifi_pos_oem_interface_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_utils_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/src/wifi_pos_main_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_ucfg_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/ptt/inc/wlan_ptt_sock_svc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_peer_obj.h"

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_set_macaddr_broadcast(struct qdf_mac_addr * __kf_p0) {
    (qdf_set_macaddr_broadcast)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_target_if_wifi_pos_deinit_dma_rings(struct wlan_objmgr_psoc * __kf_p0) {
    return (target_if_wifi_pos_deinit_dma_rings)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_ucfg_wifi_pos_measurement_request_notification(struct wlan_objmgr_pdev * __kf_p0, struct wifi_pos_req_msg * __kf_p1) {
    return (ucfg_wifi_pos_measurement_request_notification)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_wlan_objmgr_psoc_get_band_capability(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_objmgr_psoc_get_band_capability)(__kf_p0);
}

/* TU wifi_pos_main | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
