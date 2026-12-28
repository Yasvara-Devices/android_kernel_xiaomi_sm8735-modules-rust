/* Auto-generated per-TU Layer-2 Kernel ABI C glue: wcd9378_slave_dlkm::wcd9378_slave */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/component.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/soc/soundwire.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"

unsigned long __kabi_wrap_wcd9378_slave_dlkm_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_wcd9378_slave_dlkm_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

const char * __kabi_wrap_wcd9378_slave_dlkm_dev_name(const struct device * __kf_p0) {
    return (dev_name)(__kf_p0);
}

void * __kabi_wrap_wcd9378_slave_dlkm_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_wcd9378_slave_dlkm_kstrtou32(const char * __kf_p0, unsigned int __kf_p1, u32 * __kf_p2) {
    return (kstrtou32)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_wcd9378_slave_dlkm_swr_get_dev_data(const struct swr_device * __kf_p0) {
    return (swr_get_dev_data)(__kf_p0);
}

void __kabi_wrap_wcd9378_slave_dlkm_swr_set_dev_data(struct swr_device * __kf_p0, void * __kf_p1) {
    (swr_set_dev_data)(__kf_p0, __kf_p1);
}

struct swr_device * __kabi_wrap_wcd9378_slave_dlkm_to_swr_device(struct device * __kf_p0) {
    return (to_swr_device)(__kf_p0);
}

void __kabi_wrap_wcd9378_slave_dlkm_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

/* TU wcd9378_slave | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
