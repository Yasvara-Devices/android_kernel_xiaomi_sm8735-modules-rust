/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::reg_build_chan_list */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/inc/wlan_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/reg_services_public_struct.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_psoc_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_priv_objs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_callbacks.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_services_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_db.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_db_parser.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_offload_11d_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/scheduler/inc/scheduler_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_build_chan_list.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/wlan_reg_services_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"

bool __kabi_wrap_qca_cld3_wcn7750_c4_reg_is_chan_enum_invalid(enum channel_enum __kf_p0) {
    return (reg_is_chan_enum_invalid)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_reg_is_supp_pwr_mode_invalid(enum supported_6g_pwr_types __kf_p0) {
    return (reg_is_supp_pwr_mode_invalid)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_reg_modify_chan_list_for_max_chwidth_for_pwrmode(struct wlan_objmgr_pdev * __kf_p0, struct regulatory_channel * __kf_p1, enum supported_6g_pwr_types __kf_p2) {
    (reg_modify_chan_list_for_max_chwidth_for_pwrmode)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_reg_set_afc_power_event_received(struct wlan_objmgr_pdev * __kf_p0, bool __kf_p1) {
    return (reg_set_afc_power_event_received)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_reg_update_max_phymode_chwidth_for_pdev(struct wlan_objmgr_pdev * __kf_p0) {
    (reg_update_max_phymode_chwidth_for_pdev)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_wlan_objmgr_pdev_get_pdev_id(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_objmgr_pdev_get_pdev_id)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_wlan_reg_is_afc_power_event_received(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_reg_is_afc_power_event_received)(__kf_p0);
}

/* TU reg_build_chan_list | 7 static-inline wrappers | 0 asm helpers | tracepoints=false */
