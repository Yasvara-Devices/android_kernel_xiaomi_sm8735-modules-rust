/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::multibus_ipci */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/hif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/dispatcher/ipci_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_io32.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/dispatcher/dummy.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c6_hif_ce_ipa_get_ce_resource(struct hif_softc * __kf_p0, qdf_shared_mem_t ** __kf_p1, uint32_t * __kf_p2, qdf_dma_addr_t * __kf_p3) {
    (hif_ce_ipa_get_ce_resource)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_hif_ipci_config_irq_clear_cpu_affinity(struct hif_softc * __kf_p0, int __kf_p1, int __kf_p2) {
    (hif_ipci_config_irq_clear_cpu_affinity)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU multibus_ipci | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
