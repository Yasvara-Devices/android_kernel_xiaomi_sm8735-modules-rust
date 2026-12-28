/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_power */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cpu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_includes.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/mac_init_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/common/inc/wlan_qct_sys.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_misc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_host_offload.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/fwlog/dbglog_host.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_p2p.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_hostapd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/inetdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/addrconf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_lpass.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/dp/ol/inc/ol_txrx_osif_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/hif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/hif_unit_test_suspend.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/sme/inc/sme_power_save_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_flow_ctrl_v2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_driver_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_packet_filter_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/cp_stats/inc/wlan_cfg80211_mc_cp_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_request_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sar_limits.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pkt_capture/dispatcher/inc/wlan_pkt_capture_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_thermal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/igmp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/cpuidle.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/son/dispatcher/inc/son_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_wondertap.h"

struct inet6_dev * __kabi_wrap_qca_cld3_wcn7750_c0___in6_dev_get(const struct net_device * __kf_p0) {
    return (__in6_dev_get)(__kf_p0);
}

struct in_device * __kabi_wrap_qca_cld3_wcn7750_c0___in_dev_get_rtnl(const struct net_device * __kf_p0) {
    return (__in_dev_get_rtnl)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_cdp_flush_cache_rx_queue(ol_txrx_soc_handle __kf_p0) {
    (cdp_flush_cache_rx_queue)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_hdd_adapter_flush_ipv6_notifier_work(struct hdd_adapter * __kf_p0) {
    (hdd_adapter_flush_ipv6_notifier_work)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_ipv6_addr_src_scope(const struct in6_addr * __kf_p0) {
    return (ipv6_addr_src_scope)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_fw_rejuvenate_send_msg(struct wlan_objmgr_pdev * __kf_p0) {
    (ucfg_ipa_fw_rejuvenate_send_msg)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_resume(struct wlan_objmgr_pdev * __kf_p0) {
    return (ucfg_ipa_resume)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_suspend(struct wlan_objmgr_pdev * __kf_p0) {
    return (ucfg_ipa_suspend)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_uc_force_pipe_shutdown(struct wlan_objmgr_pdev * __kf_p0) {
    (ucfg_ipa_uc_force_pipe_shutdown)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_ipa_uc_ssr_cleanup(struct wlan_objmgr_pdev * __kf_p0) {
    (ucfg_ipa_uc_ssr_cleanup)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pkt_capture_resume_mon_thread(struct wlan_objmgr_vdev * __kf_p0) {
    (ucfg_pkt_capture_resume_mon_thread)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pkt_capture_suspend_mon_thread(struct wlan_objmgr_vdev * __kf_p0) {
    return (ucfg_pkt_capture_suspend_mon_thread)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_pmo_get_arp_ns_offload_dynamic_disable(struct wlan_objmgr_vdev * __kf_p0) {
    return (ucfg_pmo_get_arp_ns_offload_dynamic_disable)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_is_lpc_powersave_disabled(struct hdd_context * __kf_p0) {
    return (wlan_hdd_is_lpc_powersave_disabled)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_rx_thread_resume(struct hdd_context * __kf_p0) {
    (wlan_hdd_rx_thread_resume)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_wlan_hdd_rx_thread_suspend(struct hdd_context * __kf_p0) {
    return (wlan_hdd_rx_thread_suspend)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c0_wlan_son_deliver_tx_power(struct wlan_objmgr_vdev * __kf_p0, int32_t __kf_p1) {
    return (wlan_son_deliver_tx_power)(__kf_p0, __kf_p1);
}

/* TU wlan_hdd_power | 17 static-inline wrappers | 0 asm helpers | tracepoints=false */
