/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_load_balance */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/hif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_flow_balance.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_fisa_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_main.h"

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_calculate_per_ring_pkt_avg(ol_txrx_soc_handle __kf_p0) {
    (cdp_calculate_per_ring_pkt_avg)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_ext_grp_id_from_reo_num(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (cdp_get_ext_grp_id_from_reo_num)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_per_ring_pkt_avg(ol_txrx_soc_handle __kf_p0, uint32_t * __kf_p1, uint32_t * __kf_p2) {
    (cdp_get_per_ring_pkt_avg)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_kcpustat_cpu_fetch(struct kernel_cpustat * __kf_p0, int __kf_p1) {
    (kcpustat_cpu_fetch)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_pld_get_cpumask_for_wlan_rx_interrupts(struct device * __kf_p0, unsigned int * __kf_p1) {
    (pld_get_cpumask_for_wlan_rx_interrupts)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_qdf_cpumask_intersects(qdf_cpu_mask * __kf_p0, const qdf_cpu_mask * __kf_p1) {
    return (qdf_cpumask_intersects)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_spin_lock(qdf_spinlock_t * __kf_p0, const char * __kf_p1) {
    (qdf_spin_lock)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_spin_unlock(qdf_spinlock_t * __kf_p0) {
    (qdf_spin_unlock)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_check_is_ring_ipa_rx(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (wlan_dp_check_is_ring_ipa_rx)(__kf_p0, __kf_p1);
}

/* TU wlan_dp_load_balance | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
