/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::os_if_wifi_pos_utils */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_psoc_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wifi_pos/inc/os_if_wifi_pos_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_ucfg_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wifi_pos/inc/os_if_wifi_pos.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_ucfg_wifi_pos_deregister_osif_callbacks(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_wifi_pos_deregister_osif_callbacks)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_ucfg_wifi_pos_register_osif_callbacks(struct wlan_objmgr_psoc * __kf_p0, struct wifi_pos_osif_ops * __kf_p1) {
    return (ucfg_wifi_pos_register_osif_callbacks)(__kf_p0, __kf_p1);
}

/* TU os_if_wifi_pos_utils | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
