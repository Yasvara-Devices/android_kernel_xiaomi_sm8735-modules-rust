/* Auto-generated per-TU Layer-2 Kernel ABI C glue: wcd9378_dlkm::wcd9378 */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/soc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/tlv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/soc/soundwire.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/asoc/msm-cdc-pinctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/asoc/msm-cdc-supply.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/bindings/audio-codec-port-types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qti-regmap-debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/wcd9378/wcd9378-reg-masks.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/wcd9378/wcd9378.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/wcd9378/internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/asoc/bolero-slave-internal.h"

__u64 __kabi_wrap_wcd9378_dlkm___fswab64(__u64 __kf_p0) {
    return (__fswab64)(__kf_p0);
}

int __kabi_wrap_wcd9378_dlkm___ilog2_u32(u32 __kf_p0) {
    return (__ilog2_u32)(__kf_p0);
}

int __kabi_wrap_wcd9378_dlkm___ilog2_u64(u64 __kf_p0) {
    return (__ilog2_u64)(__kf_p0);
}

void __kabi_wrap_wcd9378_dlkm___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_wcd9378_dlkm___roundup_pow_of_two(unsigned long __kf_p0) {
    return (__roundup_pow_of_two)(__kf_p0);
}

void * __kabi_wrap_wcd9378_dlkm__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_wcd9378_dlkm_clear_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (clear_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_wcd9378_dlkm_const_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (const_test_bit)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_wcd9378_dlkm_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

void * __kabi_wrap_wcd9378_dlkm_dev_get_platdata(const struct device * __kf_p0) {
    return (dev_get_platdata)(__kf_p0);
}

void __kabi_wrap_wcd9378_dlkm_dev_set_drvdata(struct device * __kf_p0, void * __kf_p1) {
    (dev_set_drvdata)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_wcd9378_dlkm_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_wcd9378_dlkm_generic_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (generic_test_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_wcd9378_dlkm_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_wcd9378_dlkm_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

struct device_node * __kabi_wrap_wcd9378_dlkm_of_node_get(struct device_node * __kf_p0) {
    return (of_node_get)(__kf_p0);
}

void __kabi_wrap_wcd9378_dlkm_of_node_put(struct device_node * __kf_p0) {
    (of_node_put)(__kf_p0);
}

struct device_node * __kabi_wrap_wcd9378_dlkm_of_parse_phandle(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (of_parse_phandle)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_wcd9378_dlkm_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_wcd9378_dlkm_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_wcd9378_dlkm_platform_get_drvdata(const struct platform_device * __kf_p0) {
    return (platform_get_drvdata)(__kf_p0);
}

void __kabi_wrap_wcd9378_dlkm_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (set_bit)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_wcd9378_dlkm_snd_soc_component_get_drvdata(struct snd_soc_component * __kf_p0) {
    return (snd_soc_component_get_drvdata)(__kf_p0);
}

void __kabi_wrap_wcd9378_dlkm_udelay(unsigned long __kf_p0) {
    (udelay)(__kf_p0);
}

void __kabi_wrap_wcd9378_dlkm_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

int __kabi_wrap_wcd9378_dlkm_wcd9378_slave_get_master_ch(int __kf_p0) {
    return (wcd9378_slave_get_master_ch)(__kf_p0);
}

int __kabi_wrap_wcd9378_dlkm_wcd9378_slave_get_master_ch_val(int __kf_p0) {
    return (wcd9378_slave_get_master_ch_val)(__kf_p0);
}

int __kabi_wrap_wcd9378_dlkm_wcd9378_slave_get_slave_ch_val(int __kf_p0) {
    return (wcd9378_slave_get_slave_ch_val)(__kf_p0);
}

/* TU wcd9378 | 28 static-inline wrappers | 0 asm helpers | tracepoints=false */
