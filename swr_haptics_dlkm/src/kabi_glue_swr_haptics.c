/* Auto-generated per-TU Layer-2 Kernel ABI C glue: swr_haptics_dlkm::swr_haptics */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/regmap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/regulator/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/remoteproc/qcom_rproc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/soc/soundwire.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/soc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/battery_charger.h"

void __kabi_wrap_swr_haptics_dlkm___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_swr_haptics_dlkm_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_swr_haptics_dlkm_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

int __kabi_wrap_swr_haptics_dlkm_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_swr_haptics_dlkm_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_swr_haptics_dlkm_register_hboost_event_notifier(struct notifier_block * __kf_p0) {
    return (register_hboost_event_notifier)(__kf_p0);
}

void * __kabi_wrap_swr_haptics_dlkm_snd_soc_component_get_drvdata(struct snd_soc_component * __kf_p0) {
    return (snd_soc_component_get_drvdata)(__kf_p0);
}

void * __kabi_wrap_swr_haptics_dlkm_swr_get_dev_data(const struct swr_device * __kf_p0) {
    return (swr_get_dev_data)(__kf_p0);
}

void __kabi_wrap_swr_haptics_dlkm_swr_set_dev_data(struct swr_device * __kf_p0, void * __kf_p1) {
    (swr_set_dev_data)(__kf_p0, __kf_p1);
}

struct swr_device * __kabi_wrap_swr_haptics_dlkm_to_swr_device(struct device * __kf_p0) {
    return (to_swr_device)(__kf_p0);
}

int __kabi_wrap_swr_haptics_dlkm_unregister_hboost_event_notifier(struct notifier_block * __kf_p0) {
    return (unregister_hboost_event_notifier)(__kf_p0);
}

void __kabi_wrap_swr_haptics_dlkm_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

/* TU swr_haptics | 12 static-inline wrappers | 0 asm helpers | tracepoints=false */
