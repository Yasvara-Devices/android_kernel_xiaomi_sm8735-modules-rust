/* Auto-generated per-TU Layer-2 Kernel ABI C glue: swr_dlkm::soundwire */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_runtime.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/soc/soundwire.h"

void __kabi_wrap_swr_dlkm_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

void __kabi_wrap_swr_dlkm___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_swr_dlkm__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

const char * __kabi_wrap_swr_dlkm_dev_name(const struct device * __kf_p0) {
    return (dev_name)(__kf_p0);
}

void __kabi_wrap_swr_dlkm_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_swr_dlkm_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

void __kabi_wrap_swr_dlkm_list_del_init(struct list_head * __kf_p0) {
    (list_del_init)(__kf_p0);
}

int __kabi_wrap_swr_dlkm_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

struct device_node * __kabi_wrap_swr_dlkm_of_node_get(struct device_node * __kf_p0) {
    return (of_node_get)(__kf_p0);
}

void __kabi_wrap_swr_dlkm_of_node_put(struct device_node * __kf_p0) {
    (of_node_put)(__kf_p0);
}

struct swr_driver * __kabi_wrap_swr_dlkm_to_swr_driver(struct device_driver * __kf_p0) {
    return (to_swr_driver)(__kf_p0);
}

/* TU soundwire | 11 static-inline wrappers | 0 asm helpers | tracepoints=false */
