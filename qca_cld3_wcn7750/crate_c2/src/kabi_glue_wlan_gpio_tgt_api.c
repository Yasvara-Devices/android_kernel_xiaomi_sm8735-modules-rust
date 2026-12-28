/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_gpio_tgt_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/gpio/core/inc/wlan_gpio_priv_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/gpio/dispatcher/inc/wlan_gpio_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/target_type.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"

struct wlan_lmac_if_gpio_tx_ops * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_gpio_txops(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_gpio_txops)(__kf_p0);
}

/* TU wlan_gpio_tgt_api | 1 static-inline wrappers | 0 asm helpers | tracepoints=false */
