/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_cm_util */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_main_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/inc/wlan_serialization_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_roam.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c3_cm_is_link_switch_cmd(wlan_cm_id __kf_p0) {
    return (cm_is_link_switch_cmd)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_req_history_add(struct cnx_mgr * __kf_p0, struct cm_req * __kf_p1) {
    (cm_req_history_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_req_history_del(struct cnx_mgr * __kf_p0, struct cm_req * __kf_p1, enum cm_req_del_type __kf_p2) {
    (cm_req_history_del)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_sm_history_print(struct wlan_objmgr_vdev * __kf_p0) {
    (cm_sm_history_print)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_inc_return(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_inc_return)(__kf_p0);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c3_qdf_get_log_timestamp(void) {
    return (qdf_get_log_timestamp)();
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c3_qdf_nbuf_alloc_fl(qdf_device_t __kf_p0, qdf_size_t __kf_p1, int __kf_p2, int __kf_p3, int __kf_p4, const char * __kf_p5, uint32_t __kf_p6) {
    return (qdf_nbuf_alloc_fl)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_qdf_nbuf_data(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_data)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c3_qdf_nbuf_put_tail(qdf_nbuf_t __kf_p0, qdf_size_t __kf_p1) {
    return (qdf_nbuf_put_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_qdf_nbuf_set_protocol(qdf_nbuf_t __kf_p0, uint16_t __kf_p1) {
    (qdf_nbuf_set_protocol)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_sm_print_history(struct wlan_sm * __kf_p0) {
    (wlan_sm_print_history)(__kf_p0);
}

/* TU wlan_cm_util | 11 static-inline wrappers | 0 asm helpers | tracepoints=false */
