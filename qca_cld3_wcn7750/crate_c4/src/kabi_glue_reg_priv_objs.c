/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::reg_priv_objs */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/inc/wlan_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/reg_services_public_struct.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_psoc_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_priv_objs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_services_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_build_chan_list.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_host_11d.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_callbacks.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_reg_11d_host_scan_deinit(struct wlan_objmgr_psoc * __kf_p0) {
    return (reg_11d_host_scan_deinit)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_reg_11d_host_scan_init(struct wlan_objmgr_psoc * __kf_p0) {
    return (reg_11d_host_scan_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_reg_free_afc_pwr_info(struct wlan_regulatory_pdev_priv_obj * __kf_p0) {
    (reg_free_afc_pwr_info)(__kf_p0);
}

/* TU reg_priv_objs | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
