/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::target_if_spectral_netlink */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/osdep.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/wlan_tgt_def_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/hif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_hw_version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/spectral/target_if_spectral.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"

bool __kabi_wrap_qca_cld3_wcn7750_c2_is_ch_width_160_or_80p80(enum phy_ch_width __kf_p0) {
    return (is_ch_width_160_or_80p80)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_is_primaryseg_rx_inprog(struct target_if_spectral * __kf_p0, enum spectral_scan_mode __kf_p1) {
    return (is_primaryseg_rx_inprog)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_is_secondaryseg_rx_inprog(struct target_if_spectral * __kf_p0, enum spectral_scan_mode __kf_p1) {
    return (is_secondaryseg_rx_inprog)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c2_target_if_get_spectral_msg_type(enum spectral_scan_mode __kf_p0, enum spectral_msg_type * __kf_p1) {
    return (target_if_get_spectral_msg_type)(__kf_p0, __kf_p1);
}

/* TU target_if_spectral_netlink | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
