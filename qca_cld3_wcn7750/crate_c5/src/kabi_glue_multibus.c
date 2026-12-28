/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::multibus */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/hif.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_io32.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/dispatcher/dummy.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"

int __kabi_wrap_qca_cld3_wcn7750_c5_disable_irq_wake(unsigned int __kf_p0) {
    return (disable_irq_wake)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_enable_irq_wake(unsigned int __kf_p0) {
    return (enable_irq_wake)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_hif_ahb_get_context_size(void) {
    return (hif_ahb_get_context_size)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_hif_initialize_ahb_ops(struct hif_bus_ops * __kf_p0) {
    return (hif_initialize_ahb_ops)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_hif_initialize_pci_ops(struct hif_softc * __kf_p0) {
    return (hif_initialize_pci_ops)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_hif_initialize_sdio_ops(struct hif_softc * __kf_p0) {
    return (hif_initialize_sdio_ops)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_hif_initialize_snoc_ops(struct hif_bus_ops * __kf_p0) {
    return (hif_initialize_snoc_ops)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_hif_initialize_usb_ops(struct hif_bus_ops * __kf_p0) {
    return (hif_initialize_usb_ops)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_hif_pci_get_context_size(void) {
    return (hif_pci_get_context_size)();
}

int __kabi_wrap_qca_cld3_wcn7750_c5_hif_sdio_get_context_size(void) {
    return (hif_sdio_get_context_size)();
}

int __kabi_wrap_qca_cld3_wcn7750_c5_hif_snoc_get_context_size(void) {
    return (hif_snoc_get_context_size)();
}

int __kabi_wrap_qca_cld3_wcn7750_c5_hif_usb_get_context_size(void) {
    return (hif_usb_get_context_size)();
}

void __kabi_wrap_qca_cld3_wcn7750_c5_pfrm_disable_irq(struct device * __kf_p0, int __kf_p1) {
    (pfrm_disable_irq)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_pfrm_enable_irq(struct device * __kf_p0, int __kf_p1) {
    (pfrm_enable_irq)(__kf_p0, __kf_p1);
}

/* TU multibus | 14 static-inline wrappers | 0 asm helpers | tracepoints=false */
