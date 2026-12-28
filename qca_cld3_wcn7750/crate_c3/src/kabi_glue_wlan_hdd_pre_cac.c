/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_hdd_pre_cac */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_vdev_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_hostapd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_pre_cac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/pre_cac/inc/osif_pre_cac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pre_cac/dispatcher/inc/wlan_pre_cac_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_son.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c3_const_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (const_test_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_generic_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (generic_test_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c3_hdd_son_deliver_cac_status_event(struct hdd_adapter * __kf_p0, qdf_freq_t __kf_p1, bool __kf_p2) {
    return (hdd_son_deliver_cac_status_event)(__kf_p0, __kf_p1, __kf_p2);
}

struct ieee80211_channel * __kabi_wrap_qca_cld3_wcn7750_c3_ieee80211_get_channel(struct wiphy * __kf_p0, int __kf_p1) {
    return (ieee80211_get_channel)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_qdf_spin_lock_bh(qdf_spinlock_t * __kf_p0, const char * __kf_p1) {
    (qdf_spin_lock_bh)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_qdf_spin_unlock_bh(qdf_spinlock_t * __kf_p0) {
    (qdf_spin_unlock_bh)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c3_qdf_str_cmp(const char * __kf_p0, const char * __kf_p1) {
    return (qdf_str_cmp)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_ucfg_ipa_set_dfs_cac_tx(struct wlan_objmgr_pdev * __kf_p0, bool __kf_p1) {
    (ucfg_ipa_set_dfs_cac_tx)(__kf_p0, __kf_p1);
}

/* TU wlan_hdd_pre_cac | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
