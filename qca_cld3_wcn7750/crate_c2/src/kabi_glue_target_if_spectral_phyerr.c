/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::target_if_spectral_phyerr */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/osdep.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/inc/wlan_tgt_def_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/hif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_hw_version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/spectral/target_if_spectral.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"

struct target_if_psoc_spectral * __kabi_wrap_qca_cld3_wcn7750_c2_get_target_if_spectral_handle_from_psoc(struct wlan_objmgr_psoc * __kf_p0) {
    return (get_target_if_spectral_handle_from_psoc)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_is_primaryseg_expected(struct target_if_spectral * __kf_p0, enum spectral_scan_mode __kf_p1) {
    return (is_primaryseg_expected)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c2_is_secondaryseg_expected(struct target_if_spectral * __kf_p0, enum spectral_scan_mode __kf_p1) {
    return (is_secondaryseg_expected)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_t11_clamp_fft_bin_value(uint16_t __kf_p0, uint16_t __kf_p1) {
    return (clamp_fft_bin_value)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_t11_reset_160mhz_delivery_state_machine(struct target_if_spectral * __kf_p0, enum spectral_scan_mode __kf_p1) {
    (reset_160mhz_delivery_state_machine)(__kf_p0, __kf_p1);
}

/* TU target_if_spectral_phyerr | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
