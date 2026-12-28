/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_drm_c0::dp_display */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/component.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/usb/phy.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_qos.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ipc_logging.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde/sde_connector.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_hpd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_aux.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_link.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_panel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/dp/dp_audio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/display-drivers/msm/sde_hdcp.h"

int __kabi_wrap_msm_drm_c0_devm_request_irq(struct device * __kf_p0, unsigned int __kf_p1, enum irqreturn (*__kf_p2)(int, void *), unsigned long __kf_p3, const char * __kf_p4, void * __kf_p5) {
    return (devm_request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

unsigned long __kabi_wrap_msm_drm_c0_find_next_bit(const unsigned long * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2) {
    return (find_next_bit)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_msm_drm_c0_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

const char * __kabi_wrap_msm_drm_c0_sde_hdcp_version(enum sde_hdcp_version __kf_p0) {
    return (sde_hdcp_version)(__kf_p0);
}

int __kabi_wrap_msm_drm_c0_usb_register_notifier(struct usb_phy * __kf_p0, struct notifier_block * __kf_p1) {
    return (usb_register_notifier)(__kf_p0, __kf_p1);
}

void __kabi_wrap_msm_drm_c0_t29_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU dp_display | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
