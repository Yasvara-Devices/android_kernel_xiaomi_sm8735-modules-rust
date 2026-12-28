/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::target_if_wifi_pos_rx_ops */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_utils_pub.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_pasn_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/wifi_pos/inc/target_if_wifi_pos.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/wifi_pos/inc/target_if_wifi_pos_rx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_utils_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_target_if_wifi_pos_get_indirect_data(struct wifi_pos_psoc_priv_obj * __kf_p0, struct wmi_host_oem_indirect_data * __kf_p1, struct oem_data_rsp * __kf_p2, uint32_t * __kf_p3) {
    return (target_if_wifi_pos_get_indirect_data)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_target_if_wifi_pos_replenish_ring(struct wifi_pos_psoc_priv_obj * __kf_p0, uint8_t __kf_p1, void * __kf_p2, uint32_t __kf_p3) {
    return (target_if_wifi_pos_replenish_ring)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU target_if_wifi_pos_rx_ops | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
