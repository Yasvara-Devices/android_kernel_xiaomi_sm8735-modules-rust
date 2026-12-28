/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::service_ready_util */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/service_ready_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/wlan_reg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"

void __kabi_wrap_qca_cld3_wcn7750_c4___qdf_trace_noop(QDF_MODULE_ID __kf_p0, const char * __kf_p1, ...) {
    (__qdf_trace_noop)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_mem_zero(void * __kf_p0, uint32_t __kf_p1) {
    (qdf_mem_zero)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_target_psoc_get_preferred_hw_mode(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_preferred_hw_mode)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_target_psoc_get_total_mac_phy_cnt(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_total_mac_phy_cnt)(__kf_p0);
}

struct wmi_unified * __kabi_wrap_qca_cld3_wcn7750_c4_target_psoc_get_wmi_hdl(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_wmi_hdl)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_target_psoc_set_preferred_hw_mode(struct target_psoc_info * __kf_p0, uint32_t __kf_p1) {
    (target_psoc_set_preferred_hw_mode)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_target_psoc_set_sap_coex_fixed_chan_cap(struct target_psoc_info * __kf_p0, bool __kf_p1) {
    (target_psoc_set_sap_coex_fixed_chan_cap)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_target_psoc_set_sbs_lower_band_end(struct target_psoc_info * __kf_p0, uint32_t __kf_p1) {
    (target_psoc_set_sbs_lower_band_end)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_target_psoc_set_twt_ack_cap(struct target_psoc_info * __kf_p0, bool __kf_p1) {
    (target_psoc_set_twt_ack_cap)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_target_psoc_set_twt_wake_dur_and_intvl(struct target_psoc_info * __kf_p0, uint16_t __kf_p1, uint16_t __kf_p2, uint16_t __kf_p3, uint16_t __kf_p4) {
    (target_psoc_set_twt_wake_dur_and_intvl)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

struct target_psoc_info * __kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_get_tgt_if_handle(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_tgt_if_handle)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_nif_feat_cap_get(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (wlan_psoc_nif_feat_cap_get)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_nif_fw_ext_cap_get(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (wlan_psoc_nif_fw_ext_cap_get)(__kf_p0, __kf_p1);
}

/* TU service_ready_util | 13 static-inline wrappers | 0 asm helpers | tracepoints=false */
