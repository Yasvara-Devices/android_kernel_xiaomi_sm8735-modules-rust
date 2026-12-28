/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::target_if_cfr */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cfr/inc/target_if_cfr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/wlan_tgt_def_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/target_type.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_hw_version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_deinit_lmac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cfr/inc/target_if_cfr_enh.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cfr/inc/target_if_cfr_6490.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cfr/inc/target_if_cfr_adrastea.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/direct_buf_rx/inc/target_if_direct_buf_rx_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c2___qdf_test_bit(unsigned int __kf_p0, unsigned long * __kf_p1) {
    return (__qdf_test_bit)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_cfr_adrastea_deinit_pdev(struct wlan_objmgr_psoc * __kf_p0, struct wlan_objmgr_pdev * __kf_p1) {
    return (cfr_adrastea_deinit_pdev)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_cfr_adrastea_init_pdev(struct wlan_objmgr_psoc * __kf_p0, struct wlan_objmgr_pdev * __kf_p1) {
    return (cfr_adrastea_init_pdev)(__kf_p0, __kf_p1);
}

qdf_ktime_t __kabi_wrap_qca_cld3_wcn7750_c2_qdf_ktime_get(void) {
    return (qdf_ktime_get)();
}

qdf_ktime_t __kabi_wrap_qca_cld3_wcn7750_c2_qdf_ktime_real_get(void) {
    return (qdf_ktime_real_get)();
}

int64_t __kabi_wrap_qca_cld3_wcn7750_c2_qdf_ktime_to_ms(qdf_ktime_t __kf_p0) {
    return (qdf_ktime_to_ms)(__kf_p0);
}

int64_t __kabi_wrap_qca_cld3_wcn7750_c2_qdf_ktime_to_ns(qdf_ktime_t __kf_p0) {
    return (qdf_ktime_to_ns)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_qdf_timer_mod(qdf_timer_t * __kf_p0, int __kf_p1) {
    return (qdf_timer_mod)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_qdf_timer_stop(qdf_timer_t * __kf_p0) {
    return (qdf_timer_stop)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_peer_get_macaddr(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_macaddr)(__kf_p0);
}

/* TU target_if_cfr | 10 static-inline wrappers | 0 asm helpers | tracepoints=false */
