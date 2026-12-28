/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::init_cmd_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_status.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_psoc_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/service_ready_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/wlan_reg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_cmd_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/scan/inc/target_if_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/regulatory/inc/target_if_reg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/twt/inc/target_if_twt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_cdp_txrx_set_psoc_param(ol_txrx_soc_handle __kf_p0, enum cdp_psoc_param_type __kf_p1, cdp_config_param_type __kf_p2) {
    return (cdp_txrx_set_psoc_param)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_target_if_alloc_pdevs(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1) {
    return (target_if_alloc_pdevs)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_if_ext_res_cfg_enable(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1, uint8_t * __kf_p2) {
    (target_if_ext_res_cfg_enable)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_if_set_num_max_mlo_link(struct wlan_objmgr_psoc * __kf_p0, struct tgt_info * __kf_p1) {
    (target_if_set_num_max_mlo_link)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_target_if_set_reo_shared_qref_feature(struct wlan_objmgr_psoc * __kf_p0, struct tgt_info * __kf_p1) {
    (target_if_set_reo_shared_qref_feature)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_target_if_update_pdev_tgt_info(struct wlan_objmgr_psoc * __kf_p0, struct target_psoc_info * __kf_p1) {
    return (target_if_update_pdev_tgt_info)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_num_radios(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_num_radios)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_target_cap_flags(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_target_cap_flags)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_target_dp_peer_meta_data_ver(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_target_dp_peer_meta_data_ver)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_nif_fw_ext_cap_set(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    (wlan_psoc_nif_fw_ext_cap_set)(__kf_p0, __kf_p1);
}

/* TU init_cmd_api | 10 static-inline wrappers | 0 asm helpers | tracepoints=false */
